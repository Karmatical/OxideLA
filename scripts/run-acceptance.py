#!/usr/bin/env python3
"""Repeatable local checks and optional isolated Java/GPU acceptance, with an honest evidence report.

No existing server directory is used. --server-jar creates disposable worlds inside
the output directory. A completed run does not certify singleplayer or full parity.
"""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import platform
import shutil
import socket
import subprocess
import sys
import threading
import time
import uuid

ROOT = Path(__file__).resolve().parents[1]


def module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    result = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(result)
    return result


class Run:
    def __init__(self, output):
        self.output = output
        output.mkdir(parents=True, exist_ok=False)
        self.results = []
        self.report = {"platform": platform.platform(), "python": sys.version,
                       "revision": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
                       "working_diff_sha256": hashlib.sha256(subprocess.check_output(["git", "diff", "HEAD"], cwd=ROOT)).hexdigest(),
                       "results": self.results, "parity": False,
                       "unverified": ["Singleplayer: local simulation, generation and Rust save I/O are absent",
                                      "Full Java collision, inventory transactions, tick ordering and gameplay parity",
                                      "Windows DX12/Vulkan and native Wayland/display modes unless recorded separately",
                                      "Original Java screenshot parity unless a complete paired-capture manifest is supplied",
                                      "Interactive redstone/piston/fluid/vehicle mechanics; fixture loading is a separate check"]}
        paths = subprocess.check_output(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"], cwd=ROOT).decode().split("\0")
        self.report["source_sha256"] = {path: hashlib.sha256((ROOT / path).read_bytes()).hexdigest()
                                        for path in sorted(set(paths)) if path and (ROOT / path).is_file()}
        self.save()

    def save(self):
        (self.output / "report.json").write_text(json.dumps(self.report, indent=2) + "\n")

    def command(self, name, command, env=None, on_line=None, timeout=1200):
        print(f"Running {name}", flush=True)
        started = time.monotonic()
        log = self.output / f"{name}.log"
        code, error = -1, None
        try:
            with log.open("w") as stream:
                process = subprocess.Popen(command, cwd=ROOT, env={**os.environ, **(env or {})},
                                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
                def consume():
                    for line in process.stdout:
                        stream.write(line)
                        stream.flush()
                        if on_line:
                            on_line(line)
                reader = threading.Thread(target=consume, daemon=True)
                reader.start()
                try:
                    code = process.wait(timeout=timeout)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
                    error = f"Timed out after {timeout} seconds"
                finally:
                    reader.join(timeout=5)
                    process.stdout.close()
        except OSError as exception:
            error = str(exception)
        result = {"name": name, "command": command, "env": env or {}, "seconds": round(time.monotonic()-started, 3),
                  "exit_code": code, "passed": code == 0 and error is None, "log": log.name}
        if error:
            result["error"] = error
        self.results.append(result)
        self.save()
        print(f"{name}: {'PASS' if result['passed'] else 'FAIL'} ({result['seconds']}s)", flush=True)
        return result["passed"]


class Server:
    def __init__(self, jar, directory):
        self.jar, self.directory = jar, directory

    def __enter__(self):
        self.directory.mkdir(parents=True, exist_ok=True)
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", 0))
            self.port = probe.getsockname()[1]
        # The small bind/start gap can fail if another process takes the port;
        # startup then fails explicitly instead of connecting to another server.
        properties = f"server-ip=127.0.0.1\nserver-port={self.port}\nonline-mode=false\nlevel-name=world\nlevel-seed=173\nallow-flight=true\nallow-nether=false\nview-distance=3\nspawn-monsters=false\nspawn-animals=false\n"
        (self.directory / "server.properties").write_text(properties)
        (self.directory / "ops.txt").write_text("oxide_parity\noxide_survival\noxide_fixture\n")
        self.log = (self.directory / "acceptance-server.log").open("a")
        self.ready = threading.Event()
        self.process = subprocess.Popen(["java", "-Xms128M", "-Xmx1024M", "-jar", str(self.jar), "nogui"],
                                        cwd=self.directory, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        stderr=subprocess.STDOUT, text=True)
        def consume():
            for line in self.process.stdout:
                self.log.write(line)
                self.log.flush()
                if "Done (" in line:
                    self.ready.set()
        self.reader = threading.Thread(target=consume, daemon=True)
        self.reader.start()
        deadline = time.monotonic() + 120
        while not self.ready.wait(.1):
            if self.process.poll() is not None or time.monotonic() > deadline:
                self.__exit__(None, None, None)
                raise RuntimeError(f"Java server did not start; inspect {self.directory / 'acceptance-server.log'}")
        self.env = {"OXIDE_TEST_SERVER": f"127.0.0.1:{self.port}"}
        return self

    def send(self, command):
        self.process.stdin.write(command + "\n")
        self.process.stdin.flush()

    def __exit__(self, *_):
        try:
            if self.process.poll() is None:
                self.send("stop")
                self.process.wait(timeout=30)
        except (BrokenPipeError, subprocess.TimeoutExpired):
            self.process.kill()
            self.process.wait()
        self.reader.join(timeout=5)
        self.process.stdin.close()
        self.process.stdout.close()
        self.log.close()


def cargo_test(filter_=None, ignored=False):
    args = ["cargo", "test", "--release", "--locked", "-p", "oxide-client"]
    if filter_:
        args.append(filter_)
    args += ["--"] + (["--ignored"] if ignored else []) + ["--nocapture", "--test-threads=1"]
    return args


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--gpu", choices=["vulkan", "dx12"])
    parser.add_argument("--server-jar", type=Path)
    parser.add_argument("--java-client-jar", type=Path)
    parser.add_argument("--screenshots", type=Path)
    parser.add_argument("--skip-core", action="store_true", help="Re-use separately recorded fmt/clippy/unit checks")
    args = parser.parse_args()
    output = args.output or ROOT / ".local/acceptance" / uuid.uuid4().hex[:12]
    run = Run(output.resolve())
    try:
        if not args.skip_core:
            run.command("fmt", ["cargo", "fmt", "-p", "oxide-client", "--", "--check"])
            run.command("clippy", ["cargo", "clippy", "--locked", "-p", "oxide-client", "--all-targets", "--no-deps", "--", "-D", "warnings"])
            run.command("unit", cargo_test())
            run.command("registry", [sys.executable, str(ROOT / "scripts/audit-parity.py"), "--output", str(run.output / "registry.json")])
        if args.java_client_jar:
            run.report["java_client_sha1"] = hashlib.sha1(args.java_client_jar.read_bytes()).hexdigest()
            target = run.output / "vanilla-crafting.tsv"
            if run.command("java-crafting", [sys.executable, str(ROOT / "scripts/trace-crafting.py"), str(args.java_client_jar.resolve()), "--output", str(target)]):
                expected = (ROOT / "data/vanilla-crafting.tsv").read_bytes()
                run.results.append({"name": "java-crafting-reproducible", "passed": target.read_bytes() == expected})
        if args.gpu:
            run.command("gpu", cargo_test("renderer::tests", ignored=True), {"WGPU_BACKEND": args.gpu})
        if args.screenshots:
            run.command("screenshots", [sys.executable, str(ROOT / "scripts/compare-screenshots.py"), str(args.screenshots.resolve()), "--output", str(run.output / "screenshots")])
        if args.server_jar:
            jar = args.server_jar.resolve()
            run.report["java_server_sha256"] = hashlib.sha256(jar.read_bytes()).hexdigest()
            maker = module("regression_worlds", ROOT / "scripts/make-regression-worlds.py")
            fixtures = run.output / "pristine-worlds"
            maker.build(fixtures)
            # A fresh flat fixture keeps movement/interaction tests independent
            # of random spawn terrain and avoids unrelated generation on startup.
            shutil.copytree(fixtures / "redstone", run.output / "multiplayer/world")
            with Server(jar, run.output / "multiplayer") as server:
                for test in ("vanilla_chat_drop_crafting_and_armor", "vanilla_survival_death_and_respawn", "real_server_player_and_entity_stream", "real_server_chunk_boundary_streaming", "vanilla_interaction_roundtrip"):
                    def fixture_items(line):
                        if "LIVE READY:" in line:
                            for item, count in [(278, 1), (1, 64), (54, 2)]:
                                server.send(f"give Oxide_Parity {item} {count}")
                    run.command(test, cargo_test(test, ignored=True), server.env, fixture_items, timeout=180)
            for scene in json.loads((ROOT / "data/regression-scenes.json").read_text())["worlds"]:
                directory = run.output / ("fixture-" + scene["name"])
                shutil.copytree(fixtures / scene["name"], directory / "world")
                # Second pass tests Java save/reload through the client protocol.
                for repeat in range(2):
                    with Server(jar, directory) as server:
                        env = {**server.env, "OXIDE_REGRESSION_SCENE": scene["name"]}
                        run.command(f"fixture-{scene['name']}-{repeat}", cargo_test("regression_world_arrives_from_java", ignored=True), env, timeout=90)
    except Exception as error:
        run.results.append({"name": "runner", "passed": False, "error": str(error)})
    run.report["requested_checks_passed"] = bool(run.results) and all(result["passed"] for result in run.results)
    run.save()
    print(f"Report: {run.output / 'report.json'}; full parity remains unverified", flush=True)
    raise SystemExit(not run.report["requested_checks_passed"])


if __name__ == "__main__":
    main()
