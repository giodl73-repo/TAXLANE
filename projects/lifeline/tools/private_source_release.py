"""Publish exact complete source only inside the existing private repository."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from urllib.error import HTTPError
from urllib.request import Request,HTTPRedirectHandler,build_opener

from custody_paths import destination,overlaps,plain_path,strict_json
from source_custody import encoded
from runtime_custody import local_package,require

REPO='giodl73-repo/LIFELINE'
API='https://api.github.com/repos/'+REPO


class GitHub:
    def api(self,route,*,anonymous=False,missing=False,method='GET',payload=None):
        headers={'Accept':'application/vnd.github+json','X-GitHub-Api-Version':'2026-03-10','User-Agent':'LIFELINE-private-source-custody'}
        token=os.environ.get('GH_TOKEN')
        if not anonymous and token:headers['Authorization']='Bearer '+token
        if method!='GET':require(not anonymous and bool(token),'Set the intended account GH_TOKEN explicitly')
        data=encoded(payload)if payload is not None else None
        if data is not None:headers['Content-Type']='application/json'
        request=Request(API+('/'+route if route else ''),data=data,headers=headers,method=method)
        try:
            with build_opener(NoRedirect()).open(request,timeout=60)as response:
                raw=response.read(4_000_001);require(len(raw)<=4_000_000,'API JSON byte limit');return strict_json(raw)
        except HTTPError as error:
            if missing and error.code==404:return None
            raise RuntimeError('GitHub '+method+' '+route+' returned HTTP '+str(error.code))from None

    def create(self,package):
        return self.api('releases',method='POST',payload=dict(tag_name=package['tag'],target_commitish=package['commit'],name=package['title'],body=package['body'],draft=True,prerelease=False,make_latest='false'))

    def upload(self,package,name):
        env=os.environ.copy();env.pop('GH_DEBUG',None)
        subprocess.run(['gh','release','upload',package['tag'],str(package['artifacts']/name),'--repo',REPO],env=env,check=True,stdout=subprocess.DEVNULL)

    def private_bytes(self,asset,expected):
        env=os.environ.copy();env.pop('GH_DEBUG',None)
        with tempfile.TemporaryFile()as errors:
            with subprocess.Popen(['gh','api','repos/'+REPO+'/releases/assets/'+str(asset['id']),'-H','Accept: application/octet-stream'],env=env,stdout=subprocess.PIPE,stderr=errors)as process:
                try:
                    actual=stream_identity(process.stdout,expected['bytes'])
                    require(process.wait()==0,'Authenticated asset binary readback failed')
                    return actual
                except BaseException:
                    process.kill();process.wait();raise

    def anonymous_download_denied(self,url):
        # No token, cookies, gh configuration or credential-bearing redirects.
        request=Request(url,headers={'User-Agent':'LIFELINE-anonymous-source-access-check'})
        try:
            with build_opener(NoRedirect()).open(request,timeout=60)as response:
                response.read(1)
                return False
        except HTTPError as error:
            return error.code in (401,403,404)


def check_asset(client,asset,expected,package,name,published):
    require(asset['state']=='uploaded'and asset['size']==expected['bytes'],'Existing asset size/state differs; no overwrite')
    if published:require(asset['browser_download_url']==package['base']+name,'Private asset route differs')
    if asset.get('digest'):require(asset['digest']=='sha256:'+expected['sha256'],'Existing asset digest differs; no overwrite')
    else:require(client.private_bytes(asset,expected)==expected,'Authenticated full asset bytes differ; no overwrite')


def publish_or_verify(package,client,publish=False):
    def private_repo():
        repo=client.api('')
        require(repo['full_name']==REPO and repo['private']is True and repo['default_branch']=='main','Existing private repository boundary differs; no publication')
    def current_default():require(client.api('git/ref/heads/main')['object']['sha']==package['commit'],'Only current main may publish source')
    private_repo()
    commit=client.api('git/commits/'+package['commit'])
    require(commit['sha']==package['commit']and commit['tree']['sha']==package['tree'],'Hosted source commit/tree differs')
    if publish:current_default()
    require(tag_commit(client,package['tag'])in(None,package['commit']),'Existing source tag differs; no tag movement')
    release=find_release(client,package,include_drafts=publish)
    if release is None:
        require(publish,'Private source release is not published');release=client.create(package)
    check_release(release,package);assets=assets_for(client,release,package)
    for name,expected in package['files'].items():
        if name not in assets:
            require(publish and release['draft'],'Missing asset on published/read-only release; no overwrite')
            client.upload(package,name);assets=assets_for(client,release,package)
        check_asset(client,assets[name],expected,package,name,published=not release['draft'])
    require(set(assets)==set(package['files']),'Incomplete private asset set')
    if release['draft']:
        require(publish,'Source release is still draft');current_default();private_repo()
        require(tag_commit(client,package['tag'])in(None,package['commit']),'Source tag changed before publication')
        release=client.api('releases/'+str(release['id']),method='PATCH',payload={'draft':False,'make_latest':'false'});check_release(release,package)
    require(not release['draft']and tag_commit(client,package['tag'])==package['commit'],'Published private source/tag differs')
    hosted=client.api('releases/tags/'+package['tag']);check_release(hosted,package)
    require(not hosted['draft'],'Published private source is still draft')
    assets=assets_for(client,hosted,package);require(set(assets)==set(package['files']),'Published complete private assets differ')
    readback={}
    for name,expected in package['files'].items():
        check_asset(client,assets[name],expected,package,name,published=True)
        actual=client.private_bytes(assets[name],expected);require(actual==expected,'Complete authenticated asset readback differs: '+name)
        readback[name]=dict(url=package['base']+name,**actual)
        require(client.api('releases/assets/'+str(assets[name]['id']),anonymous=True,missing=True)is None,'A private source asset is anonymously accessible')
        require(client.anonymous_download_denied(package['base']+name),'A direct private source download is anonymously accessible or unverifiable')
    private_repo()
    require(client.api('',anonymous=True,missing=True)is None,'Source repository is anonymously accessible')
    require(client.api('releases/tags/'+package['tag'],anonymous=True,missing=True)is None,'Private source release is anonymously accessible')
    if publish:current_default()
    return dict(schema='lifeline.private-source-publication.v1',commit=package['commit'],tree=package['tree'],tag=package['tag'],release_id=hosted['id'],runtime_manifest_sha256=package['runtime_manifest_sha256'],authenticated_complete_readback=True,anonymous_source_access_denied=True,anonymous_direct_downloads_denied=True,files=readback,host_release_immutable=hosted.get('immutable'),scope='Exact source/private asset identity and complete authenticated bytes; anonymous repository/release/asset metadata and direct download routes denied. Source remains in the existing private repository. No source disclosure or host-enforced immutability claim.')


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--site',type=Path,required=True);parser.add_argument('--artifacts',type=Path,required=True)
    parser.add_argument('--expected-commit',required=True);parser.add_argument('--receipt',type=Path,required=True)
    mode=parser.add_mutually_exclusive_group(required=True);mode.add_argument('--publish',action='store_true');mode.add_argument('--verify-published',action='store_true')
    args=parser.parse_args();receipt=destination(args.receipt)
    require(not any(overlaps(receipt,plain_path(p))for p in [args.site,args.artifacts]),'Receipt overlaps artifacts')
    require(bool(os.environ.get('GH_TOKEN')),'Existing authorized private source access requires explicit intended-account GH_TOKEN')
    if args.publish:require(os.environ.get('GITHUB_REPOSITORY',REPO)==REPO and os.environ.get('GITHUB_REF','refs/heads/main')=='refs/heads/main','Only existing private main may publish source')
    package=local_package(args.site,args.artifacts,args.expected_commit);result=publish_or_verify(package,GitHub(),args.publish)
    receipt.parent.mkdir(parents=True,exist_ok=True)
    with receipt.open('xb')as stream:stream.write(encoded(result))
    print(json.dumps(result,indent=2))

class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, request, *args, **kwargs):
        return None

def stream_identity(stream, limit):
    total = 0;sha = hashlib.sha256()
    while True:
        block = stream.read(min(65536, limit-total+1))
        if not block:
            return dict(bytes=total, sha256=sha.hexdigest())
        total += len(block)
        require(total <= limit, 'Asset byte limit exceeded')
        sha.update(block)

def tag_commit(client, tag, anonymous=False):
    ref = client.api('git/ref/tags/'+tag, anonymous=anonymous, missing=True)
    if ref is None:
        return None
    obj = ref['object']
    for depth in range(8):
        require(re.fullmatch('[0-9a-f]{40}', obj['sha']), 'Unexpected tag object SHA')
        if obj['type'] == 'commit':
            return obj['sha']
        require(obj['type'] == 'tag', 'Source tag must resolve to a commit')
        obj = client.api('git/tags/'+obj['sha'], anonymous=anonymous)['object']
    raise ValueError('Source tag nesting exceeds limit')

def check_release(release, package):
    require(release['tag_name'] == package['tag'] and release['target_commitish'] == package['commit']
            and release['name'] == package['title'] and release['body'] == package['body']
            and not release['prerelease'], 'Existing release identity/body differs; no overwrite')

def assets_for(client, release, package, anonymous=False):
    assets = client.api('releases/'+str(release['id'])+'/assets?per_page=100', anonymous=anonymous)
    result = {asset['name']:asset for asset in assets}
    require(len(result) == len(assets) and set(result) <= set(package['files']), 'Unexpected/duplicate existing release assets')
    return result

def find_release(client, package, include_drafts):
    release = client.api('releases/tags/'+package['tag'], missing=True)
    if release is not None or not include_drafts:
        return release
    # Authenticated list responses include drafts; do not assume that a draft
    # appears in the published-by-tag endpoint, or create a duplicate on resume.
    matches = []
    for page in range(1, 101):
        rows = client.api('releases?per_page=100&page='+str(page))
        matches.extend(row for row in rows if row['tag_name'] == package['tag'])
        if len(rows) < 100:
            break
    else:
        raise ValueError('Release listing exceeds lookup bound')
    require(len(matches) <= 1, 'Multiple matching source drafts; no mutation')
    return client.api('releases/'+str(matches[0]['id'])) if matches else None
