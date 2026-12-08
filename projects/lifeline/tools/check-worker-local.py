"""Serve only the chosen runtime and qualify its actual worker with fresh Chromium."""
import argparse
import os
from pathlib import Path
import subprocess
import sys
import time
from urllib.request import urlopen

from custody_paths import destination,overlaps,plain_path

ROOT=Path(__file__).resolve().parents[1]


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--site',type=Path,required=True);parser.add_argument('--controls',type=Path,required=True)
    parser.add_argument('--native',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);parser.add_argument('--expected-commit',required=True)
    args=parser.parse_args();site=plain_path(args.site);output=destination(args.output)
    if site.name!='LIFELINE'or any(overlaps(output,plain_path(p))for p in [ROOT,site,args.controls,args.native]):raise ValueError('Use a LIFELINE artifact and separate new worker evidence')
    port=int(os.environ.get('LIFELINE_WORKER_TEST_PORT','8879'))
    if not 1024<=port<=65535:raise ValueError('Invalid worker server port')
    env=os.environ.copy();env.update(LIFELINE_DIST=str(site.parent),LIFELINE_TEST_PORT=str(port))
    with (output.parent/(output.name+'-server.log')).open('xb')as logs:
        server=subprocess.Popen([sys.executable,str(ROOT/'tools/serve-pages.py')],cwd=ROOT,env=env,stdout=logs,stderr=subprocess.STDOUT)
        try:
            url='http://127.0.0.1:'+str(port)+'/LIFELINE/'
            for _ in range(100):
                if server.poll()is not None:raise RuntimeError('Owned worker server exited; do not reuse an existing server')
                try:
                    with urlopen(url+'BUILD-MANIFEST.json',timeout=1)as response:
                        if response.status==200:break
                except OSError:time.sleep(.1)
            else:raise RuntimeError('Owned worker server startup deadline')
            if server.poll()is not None:raise RuntimeError('Owned worker server is not live')
            subprocess.run(['node',str(ROOT/'tools/check-worker-controls.mjs'),url,args.expected_commit,str(args.controls),str(args.native),str(output)],cwd=ROOT,env=env,check=True)
        finally:
            if server.poll()is None:
                server.terminate()
                try:server.wait(timeout=10)
                except subprocess.TimeoutExpired:server.kill();server.wait()


if __name__=='__main__':main()
