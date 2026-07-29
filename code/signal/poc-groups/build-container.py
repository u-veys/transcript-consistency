#!/usr/bin/env python3

import os
import subprocess
import sys

owner = os.getlogin()
image = owner + "/signal-desktop-container"
script_dir = os.path.dirname(os.path.abspath(__file__))


if __name__ == "__main__":
    docker_build_proc = subprocess.Popen(
        ["docker", "build", "--rm", "-t", image, script_dir],
        stdout=sys.stdout,
        stderr=sys.stderr,
    )
    sys.exit(docker_build_proc.wait())
