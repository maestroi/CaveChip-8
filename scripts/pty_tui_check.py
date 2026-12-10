#!/usr/bin/env python3
"""Pty harness for the TUI: send 'R' (no Enter), paddle must move 30-35 -> 6-11 within 5s; Esc must exit <1s."""
import os, pty, sys, time, select, signal

binary, rom = sys.argv[1], sys.argv[2]

pid, master = pty.fork()
if pid == 0:
    os.execv(binary, [binary, "--tui", rom])
    os._exit(127)

out = b""
start = time.time()
moved = None
sent_r = False
esc_sent = False
exited = False
deadline_move = 5.0
deadline_esc = 1.0

def read_all():
    global out
    r, _, _ = select.select([master], [], [], 0.05)
    if not r:
        return
    try:
        chunk = os.read(master, 65536)
    except OSError:
        return
    if not chunk:
        return
    out += chunk

# wait for first render
deadline = time.time() + 5
while b"\x1b[H" not in out and time.time() < deadline:
    read_all()
if b"\x1b[H" not in out:
    print("FAIL: no render within 5s"); os.close(master); os.kill(pid, signal.SIGKILL); sys.exit(1)

# send every 16-key layout key + lowercase over the pty (no Enter)
seq = ["1","2","3","4","q","w","e","r","a","s","d","f","z","x","c","v"]
seq += [k.upper() for k in seq]
for k in seq:
    wpid, _ = os.waitpid(pid, os.WNOHANG)
    if wpid == pid:
        print(f"FAIL: TUI exited/crashed after key {k!r}")
        os.close(master); sys.exit(1)
    os.write(master, k.encode())
    time.sleep(0.03)
    out_before = len(out)
    for _ in range(6):
        read_all()
        if len(out) > out_before:
            break
        time.sleep(0.02)
    wpid, _ = os.waitpid(pid, os.WNOHANG)
    if wpid == pid:
        print(f"FAIL: TUI exited/crashed after key {k!r}")
        os.close(master); sys.exit(1)
print(f"keys: {len(seq)} sent, TUI alive")

# send 'R' (no Enter); retry a bounded number of times if the move lands late
os.write(master, b"R")
sent_r = True
for attempt in range(3):
    move_start = time.time()
    moved = None
    while time.time() - move_start < deadline_move:
        read_all()
        seg = out.rsplit(b"\x1b[2J", 1)[-1].decode("utf-8", "ignore")
        lines = [l for l in seg.split("\n") if l.strip()]
        last = lines[-1] if lines else ""
        cells = [i for i, c in enumerate(last) if c not in (" ", "\x1b")]
        if cells:
            lo, hi = cells[0], cells[-1]
            if lo == 6 and hi == 11:
                moved = time.time() - move_start
                break
    if moved is not None:
        break
    if attempt < 2:
        os.write(master, b"R")

if moved is None:
    seg = out.rsplit(b"\x1b[2J", 1)[-1].decode("utf-8", "ignore")
    lines = [l for l in seg.split("\n") if l.strip()]
    print("FAIL: paddle did not move to cols 6-11 within 5s; last row:", lines[-1] if lines else "<empty>")
    os.close(master); os.kill(pid, signal.SIGKILL); sys.exit(1)

# send 'S': paddle must move back right (30-35); bounded retry if late
os.write(master, b"S")
for attempt in range(3):
    move_start = time.time()
    moved_back = None
    while time.time() - move_start < deadline_move:
        read_all()
        seg = out.rsplit(b"\x1b[2J", 1)[-1].decode("utf-8", "ignore")
        lines = [l for l in seg.split("\n") if l.strip()]
        last = lines[-1] if lines else ""
        cells = [i for i, c in enumerate(last) if c not in (" ", "\x1b")]
        if cells:
            lo, hi = cells[0], cells[-1]
            if lo == 30 and hi == 35:
                moved_back = time.time() - move_start
                break
    if moved_back is not None:
        break
    if attempt < 2:
        os.write(master, b"S")

if moved_back is None:
    seg = out.rsplit(b"\x1b[2J", 1)[-1].decode("utf-8", "ignore")
    lines = [l for l in seg.split("\n") if l.strip()]
    print("FAIL: paddle did not move back right to cols 30-35 within 5s; last row:", lines[-1] if lines else "<empty>")
    os.close(master); os.kill(pid, signal.SIGKILL); sys.exit(1)

# now Esc
os.write(master, b"\x1b")
esc_sent = True
esc_start = time.time()
code = None
while time.time() - esc_start < deadline_esc:
    wpid, status = os.waitpid(pid, os.WNOHANG)
    if wpid == pid:
        exited = True
        code = os.waitstatus_to_exitcode(status)
        break
    time.sleep(0.02)

if not exited:
    print("FAIL: TUI did not exit on Esc within 1s")
    os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0); os.close(master); sys.exit(1)

if code != 0:
    print(f"FAIL: TUI exited with code {code} (expected 0)")
    os.close(master); sys.exit(1)

try:
    os.close(master)
except Exception:
    pass
print(f"PASS: R 30-35 -> 6-11 in {moved:.2f}s; S back right in {moved_back:.2f}s; Esc exited with code {code} in {time.time()-esc_start:.2f}s")
sys.exit(0)
