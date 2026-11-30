#!/usr/bin/env python3
"""End-to-end smoke test for a LANdir host, run in CI on ubuntu + macOS + Windows.

Usage: python3 scripts/ci_smoke.py -- <host command...>
       e.g. python3 scripts/ci_smoke.py -- python3 landir.py
            python3 scripts/ci_smoke.py -- ./target/debug/landir

Spawns the host with `-i --port 0 --dir <tmpdir>` (insecure mode, random
high port, throwaway uploads dir), parses the advertised `Open <url>`
line from its stdout, then verifies over real sockets against
127.0.0.1:<port> (the host binds 0.0.0.0):

  1. GET /            -> 200, HTML page
  2. POST /upload     -> multipart field with a filename saves the file
  3. GET /files       -> JSON listing contains the uploaded name
  4. GET /fl/<name>   -> download is byte-identical to the upload

Exits 0 only if every check passes. Stdlib only, Python 3.7+.
"""
import json
import queue
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request

PAYLOAD = b"hello landir\n"
FNAME = "smoke.txt"


def host_url(proc, timeout=20):
    """Read host stdout until the `Open <url>` line; return (host, port).

    A daemon reader thread feeds a queue and the main thread waits with
    queue.get(timeout=...): select() only supports sockets on Windows,
    not pipes, so it cannot be used to wait on the child's stdout there.
    """
    lines = queue.Queue()

    def _pump():
        for line in proc.stdout:
            lines.put(line)
        lines.put(None)  # EOF sentinel: host exited

    threading.Thread(target=_pump, daemon=True).start()
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            line = lines.get(timeout=max(0.0, deadline - time.time()))
        except queue.Empty:
            break  # deadline hit
        if line is None:
            break  # host exited
        m = re.match(r"Open (\S+)", line)
        if m:
            url = m.group(1)
            m = re.search(r":(\d+)(/|#|$)", url)
            if m:
                host = re.match(r"\w+://([^:/]+)", url).group(1)
                return host, int(m.group(1))
    raise SystemExit("FAIL: no `Open <url>` line in host output")


def main():
    if len(sys.argv) < 3 or sys.argv[1] != "--":
        raise SystemExit(__doc__)
    argv = sys.argv[2:]
    tmp = tempfile.mkdtemp(prefix="landir-smoke-")
    proc = subprocess.Popen(argv + ["-i", "--port", "0", "--dir", tmp],
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            universal_newlines=True)
    try:
        host, port = host_url(proc)
        base = "http://127.0.0.1:%d" % port  # host binds 0.0.0.0

        body = urllib.request.urlopen(base + "/", timeout=5).read()
        assert b"<title>LANdir</title>" in body, "page title missing"

        boundary = "----landirsmoke"
        part = (
            "--%s\r\n"
            "Content-Disposition: form-data; name=\"file\"; filename=\"%s\"\r\n"
            "Content-Type: application/octet-stream\r\n\r\n" % (boundary, FNAME)
        ).encode() + PAYLOAD + ("\r\n--%s--\r\n" % boundary).encode()
        req = urllib.request.Request(
            base + "/upload", data=part,
            headers={"Content-Type": "multipart/form-data; boundary=" + boundary})
        resp = urllib.request.urlopen(req, timeout=5)
        assert resp.status == 200, "upload status %s" % resp.status

        listing = json.loads(urllib.request.urlopen(base + "/files",
                                                     timeout=5).read())
        names = [e["name"] for e in listing]
        assert FNAME in names, "upload missing from /files: %r" % names

        got = urllib.request.urlopen(base + "/fl/" + FNAME, timeout=5).read()
        assert got == PAYLOAD, "download differs from upload"

        print("smoke OK: %s (advertised %s:%d)" % (base, host, port))
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
