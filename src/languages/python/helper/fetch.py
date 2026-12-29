"""Works out and fetches the packages of a program, with uv or with pip.

    resolve TOOL PYTHON     each package that is needed, one to a line, for the lock
    install TOOL FOLDER     puts the packages of requirements.txt and local.txt there
    tool TOOL FOLDER        puts what wanted.txt names there, with all that it needs
    newest TOOL PYTHON      the version of what wanted.txt names
    version PATH            the version of a package in a folder, or of a wheel

`wanted.txt` has what the program asks for: a name, a version, features, a place and
whether its own code may run, with tabs between them. `known.txt` has what the lock says."""

import json
import os
import pathlib
import re
import subprocess
import sys


def plain(name):
    return re.sub(r'[-_.]+', '-', name).lower()


def run(*command):
    done = subprocess.run(command, capture_output=True, text=True)
    if done.returncode:
        sys.exit(done.stderr.strip() or done.stdout.strip())
    return done.stdout


def wanted():
    with open('wanted.txt', encoding='utf-8') as file:
        return [line.rstrip('\n').split('\t') for line in file]


def requirement(name, version, features, place):
    name += f'[{features}]' if features else ''
    if place:
        return f'{name} @ {pathlib.Path(place).as_uri()}'
    return f'{name}=={version}' if version else name


# @spec PY-014
def ready_made(every):
    """Only wheels are taken, apart from the packages whose own code may run."""
    own = [name for name, _, _, place, runs in every if runs == '1' or place and not place.endswith('.whl')]
    return ['--only-binary', ':all:', *(word for name in own for word in ('--no-binary', name))]


def resolve(tool, python, *more):
    every = wanted()
    with open('wanted.in', 'w', encoding='utf-8') as file:
        file.writelines(requirement(*one[:4]) + '\n' for one in every)
    limits = ready_made(every)
    if tool == 'uv':
        return by_uv(python, limits, more)
    said = run(sys.executable, '-m', 'pip', 'install', '--dry-run', '--quiet', '--ignore-installed', '--report', '-', '-r', 'wanted.in', *limits, *more)
    return by_pip(json.loads(said))


def by_uv(python, limits, more):
    if os.path.exists('known.txt'):
        os.replace('known.txt', 'made.txt')
    run('uv', 'pip', 'compile', 'wanted.in', '--quiet', '--universal', '--generate-hashes', '--no-header', '--python', sys.executable, '--python-version', python, '--output-file', 'made.txt', *limits, *more)
    found = {}
    now = None
    with open('made.txt', encoding='utf-8') as file:
        for line in file:
            head = re.match(r'([A-Za-z0-9][\w.-]*)(?:\[[^]]*\])?(?:==(\S+)| @ (\S+))(?: ; (.*?))?\s*\\?$', line)
            if head:
                now = found.setdefault(plain(head[1]), {'version': head[2] or '', 'prints': [], 'when': head[4] or '', 'needs': []})
            elif '--hash=' in line:
                now['prints'].append(line.strip().removeprefix('--hash=').removesuffix('\\').strip())
            elif re.match(r'\s+#', line):
                by = plain(line.strip().removeprefix('#').strip().removeprefix('via').strip().split(' ')[0])
                if by and by != '-r':
                    now.setdefault('by', []).append(by)
    for name, it in found.items():
        for by in it.get('by', []):
            if by in found:
                found[by]['needs'].append(name)
    return found


def by_pip(report):
    found, all_ = {}, report['install']
    for one in all_:
        about = one['metadata']
        prints = one['download_info'].get('archive_info', {}).get('hashes', {})
        needs = [plain(re.match(r'[\w.-]+', need)[0]) for need in about.get('requires_dist', [])]
        found[plain(about['name'])] = {'version': about['version'], 'prints': [f'{kind}:{print_}' for kind, print_ in prints.items()], 'when': '', 'needs': needs}
    for it in found.values():
        it['needs'] = [need for need in dict.fromkeys(it['needs']) if need in found]
    return found


def install(tool, folder):
    every = wanted()
    start = ['uv', 'pip', 'install', '--quiet', '--python', sys.executable, '--link-mode', 'copy'] if tool == 'uv' else [sys.executable, '-m', 'pip', 'install', '--quiet', '--no-warn-script-location', '--no-compile']
    start += ['--no-deps', '--target', folder]
    if os.path.getsize('requirements.txt'):
        run(*start, '--require-hashes', '-r', 'requirements.txt', *ready_made(every))
    for _, _, _, place, _ in every:
        if place:
            run(*start, place)
    os.makedirs(folder, exist_ok=True)
    compiled(folder)


def compiled(folder):
    """Has Python read each file once and for all, since the program's never writes that
    down. A copy of the folder has other dates, so these do not count."""
    import compileall
    import py_compile

    compileall.compile_dir(folder, quiet=2, workers=0, invalidation_mode=py_compile.PycInvalidationMode.UNCHECKED_HASH)


def add_tool(tool, folder):
    names = [requirement(*one[:4]) for one in wanted()]
    os.remove('wanted.txt')
    start = ['uv', 'pip', 'install', '--quiet', '--python', sys.executable] if tool == 'uv' else [sys.executable, '-m', 'pip', 'install', '--quiet']
    run(*start, '--target', folder, '--only-binary', ':all:', *names)


def version(path):
    if path.endswith('.whl'):
        return os.path.basename(path).split('-')[1]
    import tomllib

    with open(os.path.join(path, 'pyproject.toml'), 'rb') as file:
        return tomllib.load(file)['project']['version']


def main(command, *words):
    if command == 'resolve':
        for name, it in sorted(resolve(*words).items()):
            print(name, it['version'], ' '.join(sorted(it['prints'])), it['when'], ' '.join(sorted(it['needs'])), sep='\t')
    elif command == 'install':
        install(*words)
    elif command == 'tool':
        add_tool(*words)
    elif command == 'newest':
        name = plain(wanted()[0][0])
        print(resolve(*words, '--no-deps')[name]['version'])
    elif command == 'version':
        print(version(*words))


# Python reads this file anew in each process that compiles.
if __name__ == '__main__':
    main(*sys.argv[1:])
