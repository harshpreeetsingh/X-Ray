import subprocess
import sys
from pathlib import Path

binary = Path(sys.argv[1]).resolve()


import json
import time
from urllib.request import urlopen

with subprocess.Popen([binary, 'live'], stdout=subprocess.DEVNULL) as server:
    try:
        base = 'http://127.0.0.1:7719'
        for _ in range(50):
            assert server.poll() is None
            try:
                with urlopen(base, timeout=2) as page:
                    assert page.headers.get_content_type() == 'text/html'
                    assert b'/data' in page.read()
                break
            except ConnectionRefusedError:
                time.sleep(0.1)
            except OSError as exc:
                if not isinstance(getattr(exc, 'reason', None), ConnectionRefusedError):
                    raise
                time.sleep(0.1)
        else:
            raise RuntimeError('dashboard did not start')
        with urlopen(base + '/data', timeout=5) as response:
            assert isinstance(json.load(response), list)
        assert server.poll() is None
    finally:
        server.terminate()
