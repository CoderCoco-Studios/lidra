/* Does with a window on Windows what a person would, and says what a person would see.

     person window TITLE        waits for a shown window with that title, brings it to the front and waits
                                until something is drawn in it: its number
     person place N             left, top, width and height, in dots
     person put N X Y W H
     person type N WORDS        letters, typed into the window at the front
     person key N NAME          Enter, Tab, Space, Back (Alt+Left) or Paste
     person mouse-back N        the mouse's back button, over the page
     person close N             as its close button does
     person port PROCESS        whether that program waits for others on the network */
#define _WIN32_WINNT 0x0A00
#include <winsock2.h>
#include <iphlpapi.h>
#include <windows.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>

static const wchar_t *wanted;
static HWND found;

static BOOL CALLBACK looks(HWND window, LPARAM unused) {
  wchar_t title[400], class[100];
  if (!IsWindowVisible(window) || !GetClassNameW(window, class, 100) || wcscmp(class, L"Lidra")) return TRUE;
  GetWindowTextW(window, title, 400);
  if (wcscmp(title, wanted)) return TRUE;
  found = window;
  return FALSE;
}

/* Keys go to whatever is in front, which may be a window of somebody who uses this
   computer. So each one is sent only while the app has them, and else the test ends. */
static void mine(HWND window) {
  if (GetForegroundWindow() == window) return;
  fputs("another window is in front\n", stderr);
  exit(1);
}
/* Windows lets a program bring a window forward only when it had the last key pressed. */
static void to_front(HWND window) {
  for (int i = 0; i < 100 && GetForegroundWindow() != window; i++) {
    INPUT alt[2] = {{.type = INPUT_KEYBOARD, .ki.wVk = VK_F24}, {.type = INPUT_KEYBOARD, .ki = {.wVk = VK_F24, .dwFlags = KEYEVENTF_KEYUP}}};
    SendInput(2, alt, sizeof *alt);
    SetForegroundWindow(window);
    Sleep(30);
  }
  mine(window);
}

/* A web view drops every key until its page is drawn, which comes after the title. No
   person types into an empty window either. */
static void drawn(HWND window) {
  RECT room;
  POINT at = {0, 0};
  GetClientRect(window, &room);
  ClientToScreen(window, &at);
  int wide = room.right, tall = room.bottom, edge = 12;
  HDC screen = GetDC(0), held = CreateCompatibleDC(screen);
  BITMAPINFO how = {{.biSize = sizeof how.bmiHeader, .biWidth = wide, .biHeight = -tall, .biPlanes = 1, .biBitCount = 32}};
  DWORD *dots = 0;
  SelectObject(held, CreateDIBSection(held, &how, DIB_RGB_COLORS, (void **)&dots, 0, 0));
  for (int i = 0; i < 400; i++) {
    BitBlt(held, 0, 0, wide, tall, screen, at.x, at.y, SRCCOPY);
    GdiFlush();
    for (int down = edge; down < tall - edge; down++)
      for (int across = edge; across < wide - edge; across++)
        if (dots[down * wide + across] != dots[edge * wide + edge]) return;
    Sleep(25);
  }
  fputs("nothing is drawn in the window\n", stderr);
  exit(1);
}

static void press(WORD key, WORD letter, bool up) {
  INPUT one = {.type = INPUT_KEYBOARD, .ki = {.wVk = key, .wScan = letter ? letter : MapVirtualKeyW(key, 0), .dwFlags = (letter ? KEYEVENTF_UNICODE : 0) | (up ? KEYEVENTF_KEYUP : 0) | (key == VK_LEFT ? KEYEVENTF_EXTENDEDKEY : 0)}};
  SendInput(1, &one, sizeof one);
}
static void both(WORD held, WORD key) {
  if (held) press(held, 0, false);
  press(key, 0, false), press(key, 0, true);
  if (held) press(held, 0, true);
}

static void mouse_back(HWND window) {
  POINT to = {200, 200};
  ClientToScreen(window, &to);
  SetCursorPos(to.x, to.y);
  Sleep(50);
  mine(window);
  if (GetAncestor(WindowFromPoint(to), GA_ROOT) != window) fputs("another window is under the mouse\n", stderr), exit(1);
  INPUT two[2] = {{.type = INPUT_MOUSE, .mi = {.dwFlags = MOUSEEVENTF_XDOWN, .mouseData = XBUTTON1}}, {.type = INPUT_MOUSE, .mi = {.dwFlags = MOUSEEVENTF_XUP, .mouseData = XBUTTON1}}};
  SendInput(2, two, sizeof *two);
}

int wmain(int count, wchar_t **words) {
  SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
  const wchar_t *does = count > 2 ? words[1] : L"";
  HWND window = count > 2 ? (HWND)(intptr_t)_wtoi64(words[2]) : 0;
  RECT now;
  if (!wcscmp(does, L"window")) {
    wanted = words[2];
    for (int i = 0; i < 800 && !found; i++) EnumWindows(looks, 0), found ? (void)0 : Sleep(25);
    if (!found) return fwprintf(stderr, L"no window called %ls\n", wanted), 1;
    to_front(found);
    drawn(found);
    printf("%lld\n", (long long)(intptr_t)found);
  } else if (!wcscmp(does, L"place")) {
    GetWindowRect(window, &now);
    printf("%ld %ld %ld %ld\n", now.left, now.top, now.right - now.left, now.bottom - now.top);
  } else if (!wcscmp(does, L"put") && count == 7) {
    MoveWindow(window, _wtoi(words[3]), _wtoi(words[4]), _wtoi(words[5]), _wtoi(words[6]), TRUE);
  } else if (!wcscmp(does, L"type") && count == 4) {
    to_front(window);
    for (const wchar_t *one = words[3]; *one; one++) mine(window), press(0, *one, false), press(0, *one, true), Sleep(15);
  } else if (!wcscmp(does, L"key") && count == 4) {
    to_front(window);
    static const struct { const wchar_t *name; WORD held, key; } keys[] = {{L"Enter", 0, VK_RETURN}, {L"Tab", 0, VK_TAB}, {L"Space", 0, VK_SPACE}, {L"Back", VK_MENU, VK_LEFT}, {L"Paste", VK_CONTROL, 'V'}};
    for (size_t i = 0; i < sizeof keys / sizeof *keys; i++)
      if (!wcscmp(words[3], keys[i].name)) both(keys[i].held, keys[i].key);
    Sleep(50);
  } else if (!wcscmp(does, L"mouse-back")) {
    to_front(window), mouse_back(window);
  } else if (!wcscmp(does, L"close")) {
    PostMessageW(window, WM_CLOSE, 0, 0);
  } else if (!wcscmp(does, L"port")) {
    static char room[1 << 20];
    DWORD size = sizeof room;
    MIB_TCPTABLE_OWNER_PID *all = (void *)room;
    if (GetExtendedTcpTable(all, &size, FALSE, AF_INET, TCP_TABLE_OWNER_PID_LISTENER, 0)) return 1;
    for (DWORD i = 0; i < all->dwNumEntries; i++)
      if (all->table[i].dwOwningPid == (DWORD)_wtoi(words[2])) printf("%d\n", ntohs((u_short)all->table[i].dwLocalPort));
  } else return fputs("person: no such thing to do\n", stderr), 2;
  return 0;
}
