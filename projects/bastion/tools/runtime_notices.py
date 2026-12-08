"""Link only identical license blocks, with exact original-HTML reconstruction."""
import hashlib
import re

PRE=rb'<pre(?:\s[^>]*)?>.*?</pre>'
FIRST=rb'<div id="bastion-license-([0-9a-f]{64})">('+PRE+rb')</div>'
REF=rb'<p data-bastion-license="([0-9a-f]{64})"><a href="#bastion-license-\1">Identical complete license text</a></p>'
def digest(raw):return hashlib.sha256(raw).hexdigest()
def reconstruct(public):
    blocks={}
    def first(match):
        key=match[1];block=match[2]
        if digest(block).encode()!=key or key in blocks:raise ValueError('Distinct runtime grant identity differs')
        blocks[key]=block;return block
    raw=re.sub(FIRST,first,public,flags=re.S)
    def reference(match):
        if match[1] not in blocks:raise ValueError('Complete runtime license target absent')
        return blocks[match[1]]
    raw=re.sub(REF,reference,raw)
    if b'data-bastion-license=' in raw or b'id="bastion-license-' in raw or b'href="#bastion-license-' in raw:raise ValueError('Unrecognized runtime grant reference')
    return raw
def compact(raw):
    if len(raw)>1000000 or b'data-bastion-license=' in raw or b'bastion-license-' in raw:raise ValueError('Unsupported original runtime notice')
    blocks={};count=0
    def replace(match):
        nonlocal count
        count+=1;block=match[0];key=digest(block).encode()
        if key in blocks:
            if blocks[key]!=block:raise ValueError('Runtime block hash collision')
            return b'<p data-bastion-license="'+key+b'"><a href="#bastion-license-'+key+b'">Identical complete license text</a></p>'
        blocks[key]=block;return b'<div id="bastion-license-'+key+b'">'+block+b'</div>'
    public=re.sub(PRE,replace,raw,flags=re.S)
    if not count or reconstruct(public)!=raw:raise ValueError('Complete original runtime HTML reconstruction differs')
    return public,dict(original_bytes=len(raw),original_sha256=digest(raw),public_bytes=len(public),public_sha256=digest(public),original_blocks=count,distinct_full_blocks=len(blocks),identical_references=count-len(blocks),complete_original_html_reconstructed_byte_exact=True,scope='Original full notice retained in source. Only exact repeated PRE blocks link to the first identical full block; all original other HTML/copyright/attribution bytes remain. Not a new grant or shortened license.')
