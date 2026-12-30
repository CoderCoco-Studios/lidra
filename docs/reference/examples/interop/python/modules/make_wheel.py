"""Packs a small package, greetings, as a wheel, the form that PyPI serves."""
import zipfile

HELLO = "def hello(name: str) -> str:\n    return f'hello {name}'\n"
LOUD = "def hello(name: str) -> str:\n    return name.upper()\n"
ABOUT = 'greetings-1.2.dist-info'
files = {
    'greetings/__init__.py': '',
    'greetings/words.py': HELLO,
    'greetings/loud.py': LOUD,
    f'{ABOUT}/METADATA': 'Metadata-Version: 2.1\nName: greetings\nVersion: 1.2\n',
    f'{ABOUT}/WHEEL': 'Wheel-Version: 1.0\nGenerator: example\nRoot-Is-Purelib: true\nTag: py3-none-any\n',
}
files[f'{ABOUT}/RECORD'] = ''.join(f'{path},,\n' for path in files) + f'{ABOUT}/RECORD,,\n'
with zipfile.ZipFile('greetings-1.2-py3-none-any.whl', 'w') as wheel:
    for path, text in files.items():
        wheel.writestr(path, text)
