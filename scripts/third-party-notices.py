#!/usr/bin/env python3
"""Write the license texts of every crate linked into the macOS app.

Fails when a crate has no license text, so a release cannot omit one.
"""
import argparse
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parent.parent
CARGO = ROOT / 'scripts' / 'cargo.sh'
LICENSE_NAME = re.compile(r'(licen[sc]e|copying|copyright|notice|unlicense|[ou]fl\b)', re.IGNORECASE)
TEXT_SUFFIXES = {'', '.txt', '.md', '.mit', '.apache', '.chromium'}
OBJC2 = ['objc2-LICENSE-MIT-sheldon.txt', 'objc2-LICENSE-MIT-marquart.txt']
EGUI = ['egui-LICENSE-MIT.txt']
# Crates published without license text; see assets/licenses/README.md.
UPSTREAM = [
    (r'accesskit(_\w+)?', ['accesskit-AUTHORS.txt', 'accesskit-LICENSE-MIT.txt',
                           'accesskit-LICENSE-APACHE.txt', 'accesskit-LICENSE.chromium.txt']),
    (r'delegate', ['delegate-LICENSE-MIT.txt']),
    (r'eframe|egui([-_]\w+)?|ecolor|emath|epaint(_default_fonts)?', EGUI),
    (r'objc2(-[\w-]+)?|objc-sys|block2|dispatch2', OBJC2),
    (r'dispatch', ['objc2-LICENSE-MIT-sheldon.txt']),
    (r'profiling', ['profiling-LICENSE-MIT.txt']),
    (r'russh(-\w+)?', ['russh-LICENSE.txt']),
]


def cargo(*args):
    return subprocess.run([CARGO, *args], check=True, stdout=subprocess.PIPE, text=True).stdout


def linked_packages():
    """Return third-party packages reachable through normal dependencies."""
    host = re.search(r'^host: (.+)$', cargo('-vV'), re.MULTILINE)
    metadata = json.loads(cargo('metadata', '--locked', '--format-version', '1',
                                '--filter-platform', host.group(1)))
    nodes = {node['id']: node for node in metadata['resolve']['nodes']}
    root = metadata['resolve']['root']
    pending, linked = [root], set()
    while pending:
        package = pending.pop()
        if package not in linked:
            linked.add(package)
            pending += [dep['pkg'] for dep in nodes[package]['deps']
                        if any(kind['kind'] is None for kind in dep['dep_kinds'])]
    packages = [p for p in metadata['packages'] if p['id'] in linked - {root}]
    return sorted(packages, key=lambda p: (p['name'], p['version']))


def license_files(package):
    # Search recursively: vendored C code and fonts carry their own licenses.
    source = Path(package['manifest_path']).parent
    files = [path for path in sorted(source.rglob('*'))
             if path.is_file() and path.suffix.lower() in TEXT_SUFFIXES
             and LICENSE_NAME.search(path.name)]
    if package['name'] == 'epaint_default_fonts':
        files.append(source / 'fonts' / 'Hack-Regular.txt')
    if not any(path.parent == source for path in files):
        for pattern, names in UPSTREAM:
            if re.fullmatch(pattern, package['name']):
                files += [ROOT / 'assets' / 'licenses' / name for name in names]
                break
    return files


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    output = parser.parse_args().output
    index, texts, missing = [], {}, []
    for package in linked_packages():
        label = f"{package['name']} {package['version']}"
        index.append(f"{label} - {package['license']} - {package['repository'] or 'crates.io'}")
        files = license_files(package)
        if not files:
            missing.append(label)
        for path in files:
            text = path.read_text(encoding='utf-8', errors='replace').strip()
            users = texts.setdefault(text, [])
            if label not in users:
                users.append(label)
    if missing:
        raise SystemExit('No license text found for: ' + ', '.join(missing)
                         + '\nSee assets/licenses/README.md.')
    rule = '=' * 78
    sections = ['Console includes the following third-party Rust crates.\n\n' + '\n'.join(index)]
    sections += [f"{rule}\nUsed by: {', '.join(users)}\n{rule}\n\n{text}" for text, users in texts.items()]
    output.write_text('\n\n'.join(sections) + '\n', encoding='utf-8')
    print(f'Notices: {len(index)} crates, {len(texts)} license texts')


if __name__ == '__main__':
    main()
