"""Start and close only an owned fresh HTTP server for the real worker matrix."""
import argparse
from pathlib import Path
import socket
import subprocess
import sys
import time
from urllib.request import urlopen
from custody_paths import destination,plain_path,overlaps

ROOT=Path(__file__).resolve().parents[1]
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ['site','matrix','output']:p.add_argument('--'+name,type=Path,required=True)
    p.add_argument('--expected-commit',required=True);args=p.parse_args();site=plain_path(args.site);out=destination(args.output)
    if site.name!='BASTION' or any(overlaps(out,plain_path(x)) for x in [ROOT,site,args.matrix]):raise ValueError('Worker site/evidence locations differ or overlap')
    out.parent.mkdir(parents=True,exist_ok=True)
    with socket.socket() as probe:probe.bind(('127.0.0.1',0));port=probe.getsockname()[1]
    with (out.parent/(out.name+'-server.log')).open('xb') as log:
        server=subprocess.Popen([sys.executable,'-m','http.server',str(port),'--bind','127.0.0.1','--directory',str(site.parent)],stdout=log,stderr=log)
        try:
            url=f'http://127.0.0.1:{port}/BASTION/'
            for i in range(100):
                if server.poll() is not None:raise RuntimeError('Own worker server exited')
                try:
                    with urlopen(url,timeout=1) as response:
                        if response.status!=200:raise RuntimeError('Own server route differs')
                    break
                except OSError:time.sleep(.1)
            else:raise RuntimeError('Own server did not start')
            subprocess.run(['node',str(ROOT/'tools/check-worker-controls.mjs'),url,args.expected_commit,str(args.matrix),str(out)],cwd=ROOT,check=True)
        finally:server.terminate();server.wait(timeout=10)
if __name__=='__main__':main()
