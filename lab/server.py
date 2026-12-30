"""The website on this computer, with the choices and the lab's switch.

    python3.12 lab/server.py            http://127.0.0.1:8020
    python3.12 lab/server.py 8031       another port, to try something out
"""
import functools, http.server, json, re, sys, time, urllib.parse
import atlas, beauty, export

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 8020
INTERESTING = "create table if not exists interesting(id integer primary key, number text not null, step integer not null, remark text not null, time real not null)"


def interesting(db):
    """The worlds somebody found interesting on the page World, the newest first."""
    db.execute(INTERESTING)
    return [dict(r) for r in db.execute("select number, step, remark, time from interesting order by id desc")]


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
                "/data/compare.json": export.compare, "/api/votes": atlas.votes, "/api/interesting": interesting}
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
        elif self.path == "/api/vote" and said.get("said") in (*beauty.WIN, "neither") and {said.get("left"), said.get("right")} <= set(export.compare(db)["worlds"]):
            db.execute("insert into votes(at, said) values(?, ?)", (time.time(), json.dumps(said)))
        elif self.path == "/api/interesting" and isinstance(said.get("number"), str) and re.fullmatch(r"O[\w.:-]{1,600}", said["number"]) and type(said.get("step")) is int and said["step"] >= 0 and isinstance(said.get("remark"), str) and len(said["remark"]) <= 300:
            db.execute(INTERESTING)
            db.execute("insert into interesting(number, step, remark, time) values(?, ?, ?, ?)", (said["number"], said["step"], said["remark"], time.time()))
        else:
            return self.say("not understood", 400)
        self.say("done")


if __name__ == "__main__":
    handler = functools.partial(Page, directory=f"{atlas.ROOT}/site")
    http.server.ThreadingHTTPServer(("127.0.0.1", PORT), handler).serve_forever()
