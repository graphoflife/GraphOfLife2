"""The website on this computer, with the choices and the lab's switch.

    python3.12 lab/server.py            http://127.0.0.1:8020
"""
import functools, http.server, json, time, urllib.parse
import atlas, export

PORT = 8020


class Page(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm", ".js": "text/javascript"}

    def log_message(self, *_):
        pass

    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def at_home(self):
        """Only this computer, by its own name: another site may not reach in through the browser."""
        return self.headers.get("Host", "") in (f"127.0.0.1:{PORT}", f"localhost:{PORT}")

    def say(self, what, code=200):
        body = json.dumps(what).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        path = urllib.parse.urlsplit(self.path).path
        live = {"/api/lab": export.lab, "/data/lab.json": export.lab, "/data/atlas.json": export.worlds, "/data/tree.json": export.tree, "/data/notebook.json": lambda db: export.notebook(),
                "/data/compare.json": export.compare, "/api/votes": atlas.votes}
        if not self.at_home():
            return self.say("only on this computer", 403)
        if path in live:
            return self.say(live[path](atlas.connect()))
        super().do_GET()

    def do_POST(self):
        origin = self.headers.get("Origin", "")
        if not self.at_home() or origin not in (f"http://127.0.0.1:{PORT}", f"http://localhost:{PORT}") or self.headers.get("Content-Type") != "application/json":
            return self.say("only from this page", 403)
        said = json.loads(self.rfile.read(min(int(self.headers.get("Content-Length", 0)), 10_000)))
        db = atlas.connect()
        if self.path == "/api/pause" and isinstance(said.get("paused"), bool):
            atlas.set_switch(db, "paused", int(said["paused"]))
        elif self.path == "/api/choice" and said.get("choice") in ("follow", "pause", "close", "none") and said.get("id") in [b["id"] for b in export.tree(db)["branches"]]:
            atlas.set_switch(db, "choice " + said["id"], said["choice"])
        elif self.path == "/api/vote" and said.get("said") in ("left", "right", "equal", "neither") and {said.get("left"), said.get("right")} <= set(export.compare(db)["worlds"]):
            db.execute("insert into votes(at, said) values(?, ?)", (time.time(), json.dumps(said)))
        else:
            return self.say("not understood", 400)
        self.say("done")


if __name__ == "__main__":
    handler = functools.partial(Page, directory=f"{atlas.ROOT}/site")
    http.server.ThreadingHTTPServer(("127.0.0.1", PORT), handler).serve_forever()
