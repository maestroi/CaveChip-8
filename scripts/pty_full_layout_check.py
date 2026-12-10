#!/usr/bin/env python3
"""Pty harness: send every 16-key standard layout key (+ lowercase) over a real pty.
TUI must stay alive/rendering after each key; Esc must exit 0 within <1s."""
import os, pty, sys, time, signal, select

binary, rom = sys.argv[1], sys.argv[2]

keys = ["1","2","3","4","q","w","e","r","a","s","d","f","z","x","c","v"]
# upper-case + lowercase variants (keys are already lowercase; add uppercase)
seq = keys + [k.upper() for k in keys]

pid, master = pty.fork()
if pid == 0:
    os.execv(binary, [binary, "--tui", rom])
    os._exit(127)

time.sleep(0.3)  # let stty/raw mode + reader come up

def drain(timeout=0.05):
    end = time.time() + timeout
    while time.time() < end:
        r, _, _ = select.select([master], [], [], 0.02)
        if not r:
            continue
        try:
            if not os.read(master, 65536):
                return
        except OSError:
            return

def alive():
    wpid, status = os.waitpid(pid, os.WNOHANG)
    return wpid != pid

def send_byte(b):
    os.write(master, b)
    drain(0.06)

try:
    for k in seq:
        if not alive():
            print(f"FAIL: TUI exited/crashed after key {k!r}")
            os.close(master); sys.exit(1)
        send_byte(k.encode())
        time.sleep(0.03)
        if not alive():
            print(f"FAIL: TUI exited/crashed after key {k!r}")
            os.close(master); sys.exit(1)
        # rendering sanity: pty must still produce output (or stay alive)
        drain(0.05)

    # Esc exits 0 within <1s
    send_byte(b"\x1b")
    t0 = time.time()
    code = None
    while time.time() - t0 < 1.0:
        wpid, status = os.waitpid(pid, os.WNOHANG)
        if wpid == pid:
            code = os.waitstatus_to_exitcode(status)
            break
        drain(0.02)
    if code is None:
        print("FAIL: TUI did not exit on Esc within 1s")
        os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0); os.close(master); sys.exit(1)
    if code != 0:
        print(f"FAIL: TUI exited with code {code} (expected 0)")
        os.close(master); sys.exit(1)
    print(f"PASS: 32 keys sent, TUI alive; Esc exited with code 0 in {time.time() - t0:.2f}s")
    os.close(master)
    sys.exit(0)
finally:
    try:
        if alive():
            os.kill(pid, signal.SIGKILL); os.waitpid(pid, 0)
    except Exception:
        pass
