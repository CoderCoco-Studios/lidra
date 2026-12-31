import asyncio
import os
import time


class SoldOut(ValueError):
    pass


def reserve(item: str, amount: int = 1) -> str:
    if amount > 3:
        raise SoldOut(f'only 3 {item} left')
    return f'{amount} {item} reserved'


def read_stock(path: str) -> str:
    with open(path) as file:
        return file.read().strip()


def count_slowly(item: str) -> str:
    time.sleep(1)
    return item


async def ask_supplier(item: str) -> str:
    await asyncio.sleep(1)
    return f'{item} on its way'


def shut_down() -> int:
    os._exit(3)
