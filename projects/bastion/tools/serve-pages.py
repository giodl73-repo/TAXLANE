"""Serve only the selected local build for browser verification."""
import functools
import http.server
import os
from pathlib import Path
root=Path(os.environ.get('BASTION_DIST',Path(__file__).resolve().parents[1]/'dist')).resolve()
port=int(os.environ.get('BASTION_TEST_PORT','8780'))
http.server.ThreadingHTTPServer(('127.0.0.1',port),functools.partial(http.server.SimpleHTTPRequestHandler,directory=str(root))).serve_forever()
