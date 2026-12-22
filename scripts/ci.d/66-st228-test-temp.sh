#!/usr/bin/env bash
# Tests of the runner that gives each test program its temp folder (ST-228).
set -uo pipefail
python3 -m unittest scripts/lib/test_tmp_runner.py
