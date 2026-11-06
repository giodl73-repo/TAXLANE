"""Bounded archive path/Git identity helpers; complete upstream grants in notices/."""
import hashlib,json,os,unicodedata
from pathlib import Path,PurePosixPath

def digest(data):
    return hashlib.sha256(data).hexdigest()

def git_object(kind, data):
    return hashlib.sha1(kind.encode()+b' '+str(len(data)).encode()+b'\0'+data).hexdigest()

def strict_json(data):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError('Duplicate JSON key')
            result[key] = value
        return result
    return json.loads(data, object_pairs_hook=pairs)

def safe_path(name):
    if not isinstance(name, str):
        raise ValueError('Path must be text')
    path = PurePosixPath(name)
    reserved = {'CON','PRN','AUX','NUL','CONIN$','CONOUT$','CLOCK$'} | {f'{stem}{n}' for stem in ('COM','LPT') for n in [*range(1,10),'¹','²','³']}
    if (not name or name == '.' or str(path) != name or path.is_absolute()
            or len(name.encode('utf-8')) > 4096 or any(len(p.encode('utf-8')) > 255 for p in path.parts)
            or any(ord(c) < 32 or c in '\\:<>"|?*' for c in name)
            or any(p.rstrip(' .') != p or p.split('.')[0].rstrip(' ').upper() in reserved for p in path.parts)):
        raise ValueError('Unsafe path: '+repr(name))
    if any(p in ('.','..') for p in path.parts):
        raise ValueError('Unsafe path component')
    return path

def path_spellings(names):
    spellings = {}
    for name in names:
        safe_path(name)
        parts = PurePosixPath(name).parts
        for count in range(1,len(parts)+1):
            prefix = '/'.join(parts[:count])
            key = unicodedata.normalize('NFC',prefix).casefold()
            if key in spellings and spellings[key] != prefix:
                raise ValueError('Case/Unicode-aliasing file or directory prefix')
            spellings[key] = prefix

def path_set(names):
    path_spellings(names)
    folded = {n.casefold() for n in names}
    if len(folded) != len(names):
        raise ValueError('Duplicate or case-colliding paths')
    if any(str(parent).casefold() in folded for name in names for parent in PurePosixPath(name).parents if str(parent) != '.'):
        raise ValueError('File/ancestor path collision')

def inventory(files):
    return [dict(path=name,bytes=len(data),sha256=digest(data),mode=format(mode,'o'))
            for name,(data,mode) in sorted(files.items())]

def source_tree(files):
    root = {}
    for name,(data,mode) in files.items():
        node = root
        parts = safe_path(name).parts
        for part in parts[:-1]:
            node = node.setdefault(part,{})
        node[parts[-1]] = (mode,git_object('blob',data))
    def tree(node):
        records = []
        for name,value in node.items():
            if isinstance(value,dict):
                records.append((name.encode()+b'/',b'40000 '+name.encode()+b'\0'+bytes.fromhex(tree(value))))
            else:
                mode,oid = value
                records.append((name.encode(),format(mode,'o').encode()+b' '+name.encode()+b'\0'+bytes.fromhex(oid)))
        return git_object('tree',b''.join(row for key,row in sorted(records)))
    return tree(root)

def plain_path(path):
    lexical = Path(os.path.abspath(path))
    if os.name == 'nt' and len(lexical.parts)>1:
        safe_path('/'.join(lexical.parts[1:]))
    # Inspect the uncollapsed spelling first: resolve/abspath can hide links
    # followed by '..'. Both spelling and resolved destination are checked.
    spelling = Path(path) if Path(path).is_absolute() else Path.cwd()/path
    for part in [spelling,*spelling.parents,lexical,*lexical.parents]:
        if part.is_symlink() or (part.exists() and getattr(part.lstat(),'st_file_attributes',0)&0x400):
            raise ValueError('Destination uses a link/junction')
    return lexical.resolve()

def destination(path):
    result = plain_path(path)
    if result.exists():
        raise ValueError('Use a new destination; existing files are preserved')
    return result

def overlaps(a,b):
    return a == b or a in b.parents or b in a.parents
