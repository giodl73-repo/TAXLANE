"""Serve a selected built artifact under its real /LIFELINE/ project prefix."""
import functools
from http.server import SimpleHTTPRequestHandler,ThreadingHTTPServer
import os
from pathlib import Path

root=Path(os.environ.get('LIFELINE_DIST',Path(__file__).resolve().parents[1]/'dist')).resolve()
port=int(os.environ.get('LIFELINE_TEST_PORT','8767'))
if not 1024<=port<=65535 or not (root/'LIFELINE/index.html').is_file():
    raise ValueError('Use an existing built artifact parent and an unprivileged port')
ThreadingHTTPServer(('127.0.0.1',port),functools.partial(SimpleHTTPRequestHandler,directory=str(root))).serve_forever()
