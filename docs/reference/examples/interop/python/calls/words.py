from typing import Callable, Literal, Union


def join(words: list[str], between: str = '-', *, end: str = '') -> str:
    return between.join(words) + end


def tag(text: str, *, by: str) -> str:
    return f'<{by}>{text}</{by}>'


def longest(*words: str) -> str:
    return max(words, key=len, default='')


def describe(**sizes: int) -> str:
    return ', '.join(f'{name} {size}' for name, size in sorted(sizes.items()))


def kind_of(value: Union[str, bytes]) -> str:
    return type(value).__name__


def speed(how: Literal['fast', 'slow']) -> int:
    return 9 if how == 'fast' else 1


def check(word: str) -> str:
    if not word:
        raise ValueError('an empty word')
    return word
