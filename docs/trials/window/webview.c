/* A window of its own around a Lidra program's page, with the system's web view.
   clang -O2 webview.c -o webview $(pkg-config --cflags --libs webkitgtk-6.0)
   ./webview ./todo_screen picture.png */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <webkit/webkit.h>

static struct timespec began;
static GMainLoop *loop;
static const char *picture;

static gboolean finish(gpointer none) {
  char asks[300];
  snprintf(asks, sizeof asks, "import -window root %s; ps -e -o rss=,args= | grep -E 'WebKit|webview' | grep -v grep | awk '{all+=$1; print int($1/1024), $2} END {print \"all, MB:\", int(all/1024)}'", picture);
  system(asks);
  g_main_loop_quit(loop);
  return FALSE;
}

static void loaded(WebKitWebView *view, WebKitLoadEvent event, gpointer none) {
  if (event != WEBKIT_LOAD_FINISHED) return;
  struct timespec now;
  clock_gettime(CLOCK_MONOTONIC, &now);
  printf("page loaded after %ld ms\n", (now.tv_sec - began.tv_sec) * 1000 + (now.tv_nsec - began.tv_nsec) / 1000000);
  fflush(stdout);
  g_timeout_add(1200, finish, NULL);
}

int main(int count, char **words) {
  clock_gettime(CLOCK_MONOTONIC, &began);
  picture = words[2];
  char line[500], *address = NULL;
  setenv("BROWSER", "true", 1);
  FILE *program = popen(words[1], "r");
  if (fgets(line, sizeof line, program)) address = strstr(line, "http://");
  if (!address) return 1;
  address[strcspn(address, "\n ")] = 0;
  gtk_init();
  GtkWidget *window = gtk_window_new(), *view = webkit_web_view_new();
  gtk_window_set_default_size(GTK_WINDOW(window), 420, 560);
  gtk_window_set_child(GTK_WINDOW(window), view);
  g_signal_connect(view, "load-changed", G_CALLBACK(loaded), NULL);
  webkit_web_view_load_uri(WEBKIT_WEB_VIEW(view), address);
  gtk_window_present(GTK_WINDOW(window));
  loop = g_main_loop_new(NULL, FALSE);
  g_main_loop_run(loop);
  return 0;
}
