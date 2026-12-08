"""Private publication state-machine tests; no GitHub/network mutations."""
import copy
import hashlib
import io
import unittest
from private_source_release import REPO,publish_or_verify,stream_identity


class Fake:
    def __init__(self):
        self.package=dict(commit='a'*40,tree='b'*40,tag='source-'+'a'*40,base='https://github.com/'+REPO+'/releases/download/source-'+'a'*40+'/',title='Exact private fixture',body='Exact source and runtime identities',runtime_manifest_sha256='c'*64,
                          files={name:dict(bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest())for name,raw in [('source.tar.xz',b'source'),('receiver.zip',b'receiver')]})
        self.release=None;self.assets={};self.tag=None;self.writes=[];self.reads=[]
        self.default=self.package['commit'];self.private=True;self.bad_bytes=False;self.leak=None;self.duplicate=False;self.repo_calls=0;self.flip_private=False

    def create(self,p):
        self.release=dict(id=7,tag_name=p['tag'],target_commitish=p['commit'],name=p['title'],body=p['body'],draft=True,prerelease=False,immutable=False)
        self.writes.append(('create',7));return copy.deepcopy(self.release)

    def upload(self,p,name):
        self.assets[name]=dict(id=len(self.assets)+20,name=name,state='uploaded',size=p['files'][name]['bytes'],digest='sha256:'+p['files'][name]['sha256'],browser_download_url=p['base']+name)
        self.writes.append(('upload',name))

    def private_bytes(self,asset,expected):
        self.reads.append(asset['name'])
        return dict(expected,sha256='0'*64)if self.bad_bytes else expected

    def anonymous_download_denied(self,url):
        return self.leak!='download'

    def api(self,route,*,anonymous=False,missing=False,method='GET',payload=None):
        if anonymous:
            if (self.leak=='repository'and route=='')or(self.leak=='release'and route.startswith('releases/tags/'))or(self.leak=='asset'and route.startswith('releases/assets/')):return {'leaked':True}
            return None
        if route=='':
            self.repo_calls+=1
            return dict(full_name=REPO,private=self.private and not(self.flip_private and self.repo_calls>1),default_branch='main')
        if route.startswith('git/commits/'):return dict(sha=self.package['commit'],tree=dict(sha=self.package['tree']))
        if route=='git/ref/heads/main':return dict(object=dict(sha=self.default))
        if route.startswith('git/ref/tags/'):return dict(object=dict(type='commit',sha=self.tag))if self.tag else None
        if route.startswith('releases/tags/'):
            return copy.deepcopy(self.release)if self.release and not self.release['draft']else None
        if route.startswith('releases?'):
            rows=[copy.deepcopy(self.release)]if self.release and self.release['draft']else []
            return rows*2 if self.duplicate else rows
        if route=='releases/7/assets?per_page=100':return copy.deepcopy(list(self.assets.values()))
        if route=='releases/7':
            if method=='PATCH':
                if payload!={'draft':False,'make_latest':'false'}:raise AssertionError('Unexpected publication mutation')
                self.release['draft']=False;self.tag=self.package['commit'];self.writes.append(('publish',7))
            return copy.deepcopy(self.release)
        raise AssertionError('Unexpected API route: '+route)


class PrivateSourceRelease(unittest.TestCase):
    def test_complete_binary_stream_hash_and_bound(self):
        raw=b'complete source bytes'
        self.assertEqual(stream_identity(io.BytesIO(raw),len(raw)),dict(bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest()))
        with self.assertRaises(ValueError):stream_identity(io.BytesIO(raw),len(raw)-1)

    def test_default_advance_during_readback_cannot_emit_deploy_qualification(self):
        class Advancing(Fake):
            def private_bytes(self,asset,expected):
                self.default='d'*40
                return super().private_bytes(asset,expected)
        f=Advancing()
        with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)

    def test_new_private_source_full_readback_and_denial(self):
        f=Fake();receipt=publish_or_verify(f.package,f,True)
        self.assertTrue(receipt['authenticated_complete_readback']);self.assertTrue(receipt['anonymous_source_access_denied'])
        self.assertEqual(set(f.reads),set(f.package['files']));self.assertEqual(f.writes[-1],('publish',7))

    def test_resume_matching_unpublished_draft_by_list_and_id(self):
        f=Fake();f.create(f.package);f.upload(f.package,'receiver.zip');f.writes=[]
        publish_or_verify(f.package,f,True)
        self.assertEqual(f.writes,[('upload','source.tar.xz'),('publish',7)])

    def test_published_idempotency_and_historical_read_only(self):
        f=Fake();publish_or_verify(f.package,f,True);f.writes=[];f.default='d'*40
        publish_or_verify(f.package,f,False);self.assertEqual(f.writes,[])
        f.default=f.package['commit'];publish_or_verify(f.package,f,True);self.assertEqual(f.writes,[])

    def test_public_repository_is_rejected_before_writes(self):
        f=Fake();f.private=False
        with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)
        self.assertEqual(f.writes,[])

    def test_private_boundary_change_prevents_draft_publication(self):
        f=Fake();f.flip_private=True
        with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)
        self.assertNotIn(('publish',7),f.writes);self.assertTrue(f.release['draft'])

    def test_other_default_and_conflicting_tag_are_never_moved(self):
        for kind in ['default','tag']:
            f=Fake();setattr(f,kind,'d'*40)
            with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)
            self.assertEqual(f.writes,[])

    def test_missing_read_only_source_does_not_create(self):
        f=Fake()
        with self.assertRaises(ValueError):publish_or_verify(f.package,f,False)
        self.assertEqual(f.writes,[])

    def test_conflicting_draft_identity_and_duplicate_are_not_modified(self):
        for kind in ['body','target_commitish','duplicate']:
            f=Fake();f.create(f.package);f.writes=[]
            if kind=='duplicate':f.duplicate=True
            else:f.release[kind]='conflict'
            with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)
            self.assertEqual(f.writes,[])

    def test_existing_wrong_asset_digest_state_and_size_never_clobber(self):
        for field,value in [('digest','sha256:'+'0'*64),('state','new'),('size',99)]:
            f=Fake();f.create(f.package);f.upload(f.package,'source.tar.xz');f.assets['source.tar.xz'][field]=value;f.writes=[]
            with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)
            self.assertEqual(f.writes,[])

    def test_missing_digest_requires_authenticated_complete_bytes_before_publish(self):
        f=Fake();f.create(f.package)
        for name in f.package['files']:f.upload(f.package,name);f.assets[name].pop('digest')
        publish_or_verify(f.package,f,True);self.assertGreaterEqual(len(f.reads),4)

    def test_bad_complete_authenticated_readback_fails_qualification(self):
        f=Fake();f.bad_bytes=True
        with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)

    def test_anonymous_repository_release_or_asset_access_fails_qualification(self):
        for kind in ['repository','release','asset','download']:
            f=Fake();f.leak=kind
            with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)

    def test_missing_published_asset_and_extra_draft_asset_fail_without_overwrite(self):
        f=Fake();publish_or_verify(f.package,f,True);f.assets.pop('receiver.zip');f.writes=[]
        with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)
        self.assertEqual(f.writes,[])
        f=Fake();f.create(f.package);f.assets['unknown.bin']=dict(name='unknown.bin');f.writes=[]
        with self.assertRaises(ValueError):publish_or_verify(f.package,f,True)
        self.assertEqual(f.writes,[])


if __name__=='__main__':unittest.main()
