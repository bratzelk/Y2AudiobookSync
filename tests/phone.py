"""Exercise the same HTTPS listener as the player using disposable local peers."""
import hashlib
import http.client
import ssl
import subprocess
import sys
import urllib.parse

for mode in ("password", "key", "limit", "cancel", "expire"):
    proc = subprocess.Popen([sys.argv[1], mode], stdout=subprocess.PIPE, text=True)
    try:
        host, pin, fingerprint = proc.stdout.readline().split()
        def request(data=None):
            conn = http.client.HTTPSConnection(host, context=ssl._create_unverified_context(), timeout=5)
            conn.connect()
            cert = conn.sock.getpeercert(binary_form=True)
            assert hashlib.sha256(cert).hexdigest().upper() == fingerprint
            if data is None:
                conn.request("GET", "/")
            else:
                conn.request("POST", "/", urllib.parse.urlencode(data),
                             {"Content-Type": "application/x-www-form-urlencoded"})
            result = conn.getresponse()
            content = result.read()
            conn.close()
            if data is None:
                assert b"Connect your player" in content
                assert b"15 minutes" in content
                assert (b"password-server" in content) == (mode != "key")
                assert pin.encode() not in content
            return result.status

        if mode not in ("cancel", "expire"):
            conn = http.client.HTTPConnection(host, timeout=5)
            conn.request("GET", "/")
            redirect = conn.getresponse()
            assert redirect.status == 302 and redirect.getheader("Location") == f"https://{host}/"
            assert redirect.getheader("Cache-Control") == "no-store" and not redirect.read()
            conn.close()
            for method, authority in (("GET", "foreign.example"), ("POST", host)):
                conn = http.client.HTTPConnection(host, timeout=5)
                conn.request(method, "/", headers={"Host": authority})
                try:
                    conn.getresponse()
                except (http.client.RemoteDisconnected, ConnectionResetError):
                    pass
                else:
                    raise AssertionError("Unexpected plaintext response")
                finally:
                    conn.close()
            assert request() == 200
            data = dict(pin=pin, method=mode, server="https://books.example.test/proxy")
            if mode == "key":
                data["key"] = "a+b %&="
            else:
                data.update(username="reader", password="a+b %&=")
            for _ in range(5 if mode == "limit" else 1):
                assert request(dict(data, pin="invalid")) == 403
            if mode != "limit":
                assert request(data) == 200
        assert proc.wait(timeout=6) == 0
        print(f"Pairing {mode} passed")
    finally:
        if proc.poll() is None:
            proc.terminate()
            proc.wait()
