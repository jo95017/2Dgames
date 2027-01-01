"""Puts the signing certificate in a keychain of its own on a GitHub machine, or removes it.

    python3 -I packaging/mac-certificate.py add FOLDER
    python3 -I packaging/mac-certificate.py remove FOLDER

Adding makes FOLDER, which ends up with signing.keychain-db and notary.p8. The secrets come from
the environment: DEVELOPER_ID_P12 (in base64), DEVELOPER_ID_PASSWORD and NOTARY_KEY. They are
written only to private files, so that the shell never handles them.

Not for use on your own Mac, where it would change which keychains are searched.
"""

import base64
import binascii
import os
import secrets
import shutil
import subprocess
import sys
from pathlib import Path


def security(*words):
    done = subprocess.run(["security", *words], capture_output=True, text=True, check=False)
    if done.returncode:
        # Only the step is named, because the words can include a password.
        sys.exit(f"security {words[0]} failed: {done.stderr.strip()}")


def secret(name):
    value = os.environ.get(name, "").strip()
    if not value:
        sys.exit(f"The secret {name} is missing. Is it in the release environment?")
    return value


def add(folder):
    certificate = secret("DEVELOPER_ID_P12")
    unlock = secret("DEVELOPER_ID_PASSWORD")
    notary = secret("NOTARY_KEY")
    try:
        certificate = base64.b64decode("".join(certificate.split()), validate=True)
    except binascii.Error:
        sys.exit("The secret DEVELOPER_ID_P12 is not in base64.")

    os.umask(0o077)
    folder.mkdir()
    (folder / "notary.p8").write_text(notary + "\n")
    file = folder / "certificate.p12"
    file.write_bytes(certificate)

    keychain = str(folder / "signing.keychain-db")
    password = secrets.token_hex(24)
    security("create-keychain", "-p", password, keychain)
    # It stays open for four hours, which is longer than the job may last.
    security("set-keychain-settings", "-lut", "14400", keychain)
    security("unlock-keychain", "-p", password, keychain)
    security("import", str(file), "-k", keychain, "-P", unlock, "-T", "/usr/bin/codesign")
    file.unlink()
    # Lets codesign use the key without a question that nobody is there to answer.
    security(
        "set-key-partition-list", "-S", "apple-tool:,apple:", "-s", "-k", password, keychain
    )
    security("list-keychains", "-d", "user", "-s", keychain, "login.keychain-db")


def remove(folder):
    keychain = folder / "signing.keychain-db"
    try:
        if keychain.exists():
            security("delete-keychain", str(keychain))
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def main():
    if os.environ.get("GITHUB_ACTIONS") != "true":
        sys.exit("This is only for GitHub Actions.")
    steps = {"add": add, "remove": remove}
    if len(sys.argv) != 3 or sys.argv[1] not in steps:
        sys.exit("Say add or remove, and a folder.")
    steps[sys.argv[1]](Path(sys.argv[2]))


main()
