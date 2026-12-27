#!/usr/bin/env python3
"""Exercise Pulse on a running English test world with commands enabled."""
import argparse
import json
import subprocess
import time


def check(socket):
    def expect(action, prefix):
        reply = subprocess.check_output(
            ["horizon-ctl", "--socket", socket, "command", f"pulse profile {action}"],
            timeout=15,
        )
        result = json.loads(reply)
        lines = result.get("chat", [])
        if not result.get("ok") or not lines or not lines[0].startswith(prefix):
            raise SystemExit(f"{action} failed with {result}")
        return lines

    expect("start", "Ticks to record · 200.")
    time.sleep(0.6)
    expect("report", "Recording ·")
    expect("stop", "Stopping after ")
    final = expect("report", "Recorded ticks ·")
    # Stopping inside a profiled hook used to leave Horizon's recorder busy.
    expect("start 1", "Ticks to record · 1.")
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        lines = expect("report", ("Recording ·", "Recorded ticks ·"))
        if lines[0] == "Recorded ticks · 1":
            print(f"{final[0]} before restart, one tick after restart")
            return
        time.sleep(0.05)
    raise SystemExit("The one-tick recording did not finish")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--socket", required=True)
    check(parser.parse_args().socket)
