#!/usr/bin/env python3
"""Measure only owned, synthetic QA processes; never attach to the user's app."""
import argparse
import json
import os
import re
import hashlib
import platform
from pathlib import Path
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary', required=True, type=Path)
parser.add_argument('--output', required=True, type=Path)
parser.add_argument('--seconds', type=float, default=6.0)
parser.add_argument('--repeats', type=int, default=1)
parser.add_argument('--scenes', nargs='+', default=['login-reference', 'workspace', 'logs-reference'])
args = parser.parse_args()
binary = args.binary.resolve()
if b'SSH_CONSOLE_QA_SCENE' not in binary.read_bytes():
    parser.error('Use a release build with --features qa; production apps are not profiling fixtures.')
if not set(args.scenes) <= {'login-reference', 'workspace', 'logs-reference'}:
    parser.error('Only isolated, known QA scenes are supported.')
if args.seconds < 1 or args.repeats < 1:
    parser.error('Use at least one second and one repetition.')
args.output.mkdir(parents=True, exist_ok=True)
(args.output / 'environment.json').write_text(json.dumps({
    'binary': str(binary), 'sha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
    'platform': platform.platform(), 'warmup_seconds': args.seconds,
    'window_logical_pixels': [1280, 800], 'native_decorations': True,
}, indent=2) + '\n')
records = []
for scene in args.scenes:
    for repetition in range(args.repeats):
        env = {key: value for key, value in os.environ.items() if not key.startswith('SSH_CONSOLE_QA_')}
        env['SSH_CONSOLE_QA_SCENE'] = scene
        with (args.output / f'{scene}-{repetition}.stderr').open('w') as stderr:
            process = subprocess.Popen([str(binary)], env=env, stdout=subprocess.DEVNULL, stderr=stderr)
            try:
                time.sleep(args.seconds)
                if process.poll() is not None:
                    raise RuntimeError(f'{scene} exited before measurement (status {process.returncode}); see its stderr file')
                record = {'scene': scene, 'repetition': repetition, 'pid': process.pid}
                record['rss_kib'] = int(subprocess.check_output(['/bin/ps', '-o', 'rss=', '-p', str(process.pid)], text=True))
                for name, command in [
                    ('footprint', ['/usr/bin/footprint', '-p', str(process.pid), '-f', 'bytes', '--noCategories']),
                    ('vmmap', ['/usr/bin/vmmap', '-summary', str(process.pid)]),
                ]:
                    result = subprocess.run(command, capture_output=True, text=True, timeout=30)
                    (args.output / f'{scene}-{repetition}.{name}.txt').write_text(result.stdout + result.stderr)
                    if result.returncode:
                        raise RuntimeError(f'{name} failed: {result.stderr.strip()}')
                footprint = (args.output / f'{scene}-{repetition}.footprint.txt').read_text()
                for field in ['phys_footprint', 'phys_footprint_peak']:
                    match = re.search(rf'{field}:\s+(\d+) B', footprint)
                    if not match:
                        raise RuntimeError(f'Missing {field} in footprint output')
                    record[field + '_bytes'] = int(match.group(1))
                records.append(record)
                print(json.dumps(record), flush=True)
                (args.output / 'results.json').write_text(json.dumps(records, indent=2) + '\n')
            finally:
                if process.poll() is None:
                    process.terminate()  # Only the QA child created above.
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
