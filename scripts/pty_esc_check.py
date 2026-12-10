#!/usr/bin/env python3
"""Pty harness: send Esc (0x1b) as the first byte; TUI must exit 0 within <1s."""
import os, pty, sys, time, signal, select

binary, rom = sys.argv[1], sys.argv[2]

pid, master = pty.fork()
if pid == 0:
    os.execv(binary, [binary, "--tui", rom])
    os._exit(127)

time.sleep(0.3)  # let stty/raw mode + reader thread come up
os.write(master, b"\x1b")

t0 = time.time()
code = None
while time.time() - t0 < 1.0:
    wpid, status = os.waitpid(pid, os.WNOHANG)
    if wpid == pid:
        code = os.waitstatus_to_exitcode(status)
        break
    r, _, _ = select.select([master], [], [], 0.02)
    if r:
        try:
            os.read(master, 65536)
        except OSError:
            pass

if code is None:
    print("FAIL: TUI did not exit on Esc within 1s")
    os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
    os.close(master)
    sys.exit(1)

if code != 0:
    print(f"FAIL: TUI exited with code {code} (expected 0)")
    os.close(master)
    sys.exit(1)

print(f"PASS: Esc exited with code 0 in {time.time() - t0:.2f}s")
os.close(master)
sys.exit(0)
