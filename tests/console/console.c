/* A console of its own on Windows, seen and used from outside, as tmux does elsewhere.
     console start COLUMNS ROWS LINE   starts a program in a new console, and prints its number
     console see NUMBER                prints the rows that the window shows, and its cursor
     console colors NUMBER             prints the color of each letter of those rows
     console modes NUMBER              prints how the console is set
     console type NUMBER TEXT          types letters
     console key NUMBER NAME           presses one key
     console size NUMBER COLUMNS ROWS  makes the window another size
     console end NUMBER                closes the window */
#define _WIN32_WINNT 0x0A00
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>

static HANDLE in, out;

static int fails(const char *what) { return fprintf(stderr, "console: %s: %lu\n", what, GetLastError()), 1; }

static void say(const wchar_t *what, int size) {
  char room[8192];
  int made = WideCharToMultiByte(CP_UTF8, 0, what, size, room, sizeof room, 0, 0);
  fwrite(room, 1, made, stdout);
}
static void press(WORD key, wchar_t letter, DWORD holding) {
  INPUT_RECORD both[2] = {0};
  for (int i = 0; i < 2; i++) {
    both[i].EventType = KEY_EVENT;
    both[i].Event.KeyEvent = (KEY_EVENT_RECORD){.bKeyDown = !i, .wRepeatCount = 1, .wVirtualKeyCode = key, .wVirtualScanCode = MapVirtualKeyW(key, MAPVK_VK_TO_VSC), .uChar.UnicodeChar = letter, .dwControlKeyState = holding};
  }
  DWORD done;
  WriteConsoleInputW(in, both, 2, &done);
}
static int set_size(int columns, int rows) {
  SMALL_RECT least = {0, 0, 0, 0}, all = {0, 0, columns - 1, rows - 1};
  SetConsoleWindowInfo(out, TRUE, &least);
  return SetConsoleScreenBufferSize(out, (COORD){columns, rows}) && SetConsoleWindowInfo(out, TRUE, &all) ? 0 : fails("size");
}
static int start(int columns, int rows, wchar_t *line) {
  STARTUPINFOW how = {.cb = sizeof how, .dwFlags = STARTF_USECOUNTCHARS | STARTF_USESHOWWINDOW, .dwXCountChars = columns, .dwYCountChars = rows, .wShowWindow = SW_HIDE};
  PROCESS_INFORMATION made;
  if (!CreateProcessW(0, line, 0, 0, FALSE, CREATE_NEW_CONSOLE, 0, 0, &how, &made)) return fails("start");
  printf("%lu\n", made.dwProcessId);
  return 0;
}

int wmain(int count, wchar_t **words) {
  if (count == 5 && !wcscmp(words[1], L"start")) return start(_wtoi(words[2]), _wtoi(words[3]), words[4]);
  if (count < 3) return 2;
  FreeConsole();
  /* A console is there a moment after its program has started. */
  for (int turn = 0; !AttachConsole(_wtoi(words[2])); turn++) {
    if (turn == 100) return fails("attach");
    Sleep(20);
  }
  in = CreateFileW(L"CONIN$", GENERIC_READ | GENERIC_WRITE, 3, 0, OPEN_EXISTING, 0, 0);
  out = CreateFileW(L"CONOUT$", GENERIC_READ | GENERIC_WRITE, 3, 0, OPEN_EXISTING, 0, 0);
  CONSOLE_SCREEN_BUFFER_INFO how;
  if (!GetConsoleScreenBufferInfo(out, &how)) return fails("look");
  int wide = how.srWindow.Right - how.srWindow.Left + 1, tall = how.srWindow.Bottom - how.srWindow.Top + 1;
  if (!wcscmp(words[1], L"see") || !wcscmp(words[1], L"colors")) {
    CHAR_INFO *cells = calloc(wide * tall, sizeof *cells);
    SMALL_RECT all = how.srWindow;
    if (!ReadConsoleOutputW(out, cells, (COORD){wide, tall}, (COORD){0, 0}, &all)) return fails("read");
    for (int y = 0; y < tall; y++) {
      for (int x = 0; x < wide; x++) {
        CHAR_INFO cell = cells[y * wide + x];
        if (words[1][0] == 'c') printf("%02x ", cell.Attributes & 255);
        else if (!(cell.Attributes & COMMON_LVB_TRAILING_BYTE)) say(&cell.Char.UnicodeChar, 1);
      }
      printf("\n");
    }
    return 0;
  }
  if (!wcscmp(words[1], L"modes")) {
    DWORD one, two;
    CONSOLE_CURSOR_INFO cursor;
    GetConsoleMode(in, &one), GetConsoleMode(out, &two), GetConsoleCursorInfo(out, &cursor);
    printf("%lx %lx %d\n", one, two, cursor.bVisible);
    return 0;
  }
  if (!wcscmp(words[1], L"type")) {
    for (wchar_t *at = words[3]; *at; at++) {
      SHORT key = VkKeyScanW(*at);
      press(key == -1 ? 0 : key & 255, *at, key != -1 && key & 256 ? SHIFT_PRESSED : 0);
    }
    return 0;
  }
  if (!wcscmp(words[1], L"key")) {
    static const struct { const wchar_t *name; WORD key; wchar_t letter; DWORD holding; } all[] = {
      {L"Enter", VK_RETURN, 13, 0}, {L"Tab", VK_TAB, 9, 0}, {L"Escape", VK_ESCAPE, 27, 0}, {L"Backspace", VK_BACK, 8, 0},
      {L"Up", VK_UP, 0, ENHANCED_KEY}, {L"Down", VK_DOWN, 0, ENHANCED_KEY}, {L"Left", VK_LEFT, 0, ENHANCED_KEY}, {L"Right", VK_RIGHT, 0, ENHANCED_KEY},
      {L"C-b", 'B', 2, LEFT_CTRL_PRESSED}, {L"C-c", 'C', 3, LEFT_CTRL_PRESSED}, {L"C-o", 'O', 15, LEFT_CTRL_PRESSED}, {L"C-z", 'Z', 26, LEFT_CTRL_PRESSED},
    };
    for (size_t i = 0; i < sizeof all / sizeof *all; i++)
      if (!wcscmp(words[3], all[i].name)) return press(all[i].key, all[i].letter, all[i].holding), 0;
    return 2;
  }
  if (!wcscmp(words[1], L"size")) return set_size(_wtoi(words[3]), _wtoi(words[4]));
  if (!wcscmp(words[1], L"end")) {
    /* What is in a console ends with it, and this is to say how it went. */
    HWND window = GetConsoleWindow();
    FreeConsole();
    return PostMessageW(window, WM_CLOSE, 0, 0) ? 0 : fails("end");
  }
  return 2;
}
