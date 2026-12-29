"""Hold a remote-desktop connection to wayvnc, so that the desktop has a mouse and a
keyboard, and press a key for each line read: `F11` or `Return`."""

import socket
import struct
import sys
import time

KEYS = {"F11": 0xFFC8, "Return": 0xFF0D}

link = socket.create_connection(("127.0.0.1", 5900), timeout=20)


def read(count):
    data = b""
    while len(data) < count:
        part = link.recv(count - len(data))
        if not part:
            sys.exit("the connection closed")
        data += part
    return data


read(12)
link.sendall(b"RFB 003.008\n")
offered = read(read(1)[0])
if 1 not in offered:
    sys.exit(f"no open security type in {offered!r}")
link.sendall(b"\x01")
if read(4) != b"\0\0\0\0":
    sys.exit("refused")
link.sendall(b"\x01")
width, height = struct.unpack(">HH", read(4))
read(16)
read(struct.unpack(">I", read(4))[0])
link.sendall(struct.pack(">BBHH", 5, 0, width // 2, height // 2))
print("connected", flush=True)

for line in sys.stdin:
    code = KEYS[line.strip()]
    for down in (1, 0):
        link.sendall(struct.pack(">BBxxI", 4, down, code))
        time.sleep(0.2)
