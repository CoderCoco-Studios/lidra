//// gk_view
/* The small part for GTK 4, which shows on Linux how an app looks with a system's own
   controls. Each view is a widget, and `inner` is what holds the others.
   docs/intent/native/native-design.md
   @spec NATIVE-001 */
typedef struct gk_view { void *widget, *inner, *label, *box, *bar, *back, *title, *style, *scrim, *moves; void *list; int kind, many; bool sets; double *steps; int count; char **words; } gk_view;
typedef struct { int x, y, w, h; } gk_box;
//// gk
/* What is used of GTK, looked up while the program runs. */
#define GK_CALLS(X) \
  X(void, gtk_disable_setlocale, (void)) X(void, g_set_prgname, (const char *)) X(int, gtk_init_check, (void)) \
  X(void *, g_main_loop_new, (void *, int)) X(void, g_main_loop_run, (void *)) X(unsigned, g_idle_add, (int (*)(void *), void *)) \
  X(unsigned long, g_signal_connect_data, (void *, const char *, void (*)(void), void *, void *, int)) \
  X(void *, g_object_new, (unsigned long, const char *, ...)) X(void *, g_object_ref_sink, (void *)) X(void, g_object_unref, (void *)) X(void, g_object_set_data, (void *, const char *, void *)) X(void *, g_object_get_data, (void *, const char *)) X(void, g_object_set, (void *, const char *, ...)) X(void, g_object_get, (void *, const char *, ...)) \
  X(void *, gtk_window_new, (void)) X(void, gtk_window_set_default_size, (void *, int, int)) X(void, gtk_window_set_child, (void *, void *)) X(void, gtk_window_present, (void *)) X(void, gtk_window_get_default_size, (void *, int *, int *)) X(int, gtk_window_is_maximized, (void *)) X(void, gtk_window_maximize, (void *)) X(void *, gdk_display_get_monitors, (void *)) X(void *, g_list_model_get_item, (void *, unsigned)) X(void, gdk_monitor_get_geometry, (void *, gk_box *)) X(void, gtk_window_destroy, (void *)) X(void, gtk_window_set_title, (void *, const char *)) \
  X(void *, gtk_box_new, (int, int)) X(void, gtk_box_append, (void *, void *)) X(void, gtk_box_remove, (void *, void *)) X(void, gtk_box_reorder_child_after, (void *, void *, void *)) \
  X(void *, gtk_custom_layout_new, (int (*)(void *), void (*)(void *, int, int, int *, int *, int *, int *), void (*)(void *, int, int, int))) X(void, gtk_widget_set_layout_manager, (void *, void *)) \
  X(void, gtk_widget_measure, (void *, int, int, int *, int *, int *, int *)) X(void, gtk_widget_size_allocate, (void *, const gk_box *, int)) X(void, gtk_widget_queue_resize, (void *)) X(void, gtk_widget_queue_allocate, (void *)) X(void, gtk_widget_queue_draw, (void *)) \
  X(void *, gtk_widget_get_first_child, (void *)) X(void *, gtk_widget_get_next_sibling, (void *)) X(void *, gtk_widget_get_parent, (void *)) X(void, gtk_widget_set_visible, (void *, int)) X(void, gtk_widget_set_tooltip_text, (void *, const char *)) X(void, gtk_widget_set_hexpand, (void *, int)) X(void, gtk_widget_set_vexpand, (void *, int)) X(void, gtk_widget_set_opacity, (void *, double)) X(void, gtk_widget_set_overflow, (void *, int)) X(void, gtk_widget_set_halign, (void *, int)) \
  X(void, gtk_widget_add_css_class, (void *, const char *)) X(void, gtk_widget_remove_css_class, (void *, const char *)) X(void *, gtk_widget_get_style_context, (void *)) X(void, gtk_style_context_add_provider, (void *, void *, unsigned)) X(void, gtk_style_context_add_provider_for_display, (void *, void *, unsigned)) X(void *, gtk_css_provider_new, (void)) X(void, gtk_css_provider_load_from_data, (void *, const char *, ssize_t)) \
  X(void *, gtk_label_new, (const char *)) X(void, gtk_label_set_text, (void *, const char *)) X(void, gtk_label_set_markup, (void *, const char *)) X(void, gtk_label_set_wrap, (void *, int)) X(void, gtk_label_set_wrap_mode, (void *, int)) X(void, gtk_label_set_xalign, (void *, float)) \
  X(void *, gtk_button_new, (void)) X(void, gtk_button_set_label, (void *, const char *)) X(void, gtk_button_set_icon_name, (void *, const char *)) X(void, gtk_button_set_child, (void *, void *)) \
  X(void *, gtk_switch_new, (void)) X(void, gtk_switch_set_active, (void *, int)) X(int, gtk_switch_get_active, (void *)) \
  X(void *, gtk_entry_new, (void)) X(void, gtk_editable_set_text, (void *, const char *)) X(const char *, gtk_editable_get_text, (void *)) X(void, gtk_editable_set_position, (void *, int)) X(int, gtk_editable_get_position, (void *)) \
  X(void *, gtk_drop_down_new_from_strings, (const char *const *)) X(void, gtk_drop_down_set_model, (void *, void *)) X(void, gtk_drop_down_set_selected, (void *, unsigned)) X(unsigned, gtk_drop_down_get_selected, (void *)) X(void *, gtk_string_list_new, (const char *const *)) X(void, gtk_string_list_append, (void *, const char *)) X(const char *, gtk_string_list_get_string, (void *, unsigned)) \
  X(void *, gtk_menu_button_new, (void)) X(void, gtk_menu_button_set_label, (void *, const char *)) X(void, gtk_menu_button_set_popover, (void *, void *)) X(void, gtk_menu_button_popdown, (void *)) X(void *, gtk_popover_new, (void)) X(void, gtk_popover_set_child, (void *, void *)) X(void *, gtk_calendar_new, (void)) X(void *, gtk_calendar_get_date, (void *)) X(void, gtk_calendar_select_day, (void *, void *)) X(void *, g_date_time_new_utc, (int, int, int, int, int, double)) X(char *, g_date_time_format, (void *, const char *)) X(void, g_date_time_unref, (void *)) X(void, g_free, (void *)) \
  X(void, gtk_accessible_update_state, (void *, int, ...)) X(void, gtk_accessible_update_relation, (void *, int, ...)) X(unsigned long, gtk_button_get_type, (void)) X(void, gtk_box_set_homogeneous, (void *, int)) \
  X(void *, gtk_scale_new_with_range, (int, double, double, double)) X(void, gtk_scale_set_draw_value, (void *, int)) X(void, gtk_scale_set_digits, (void *, int)) X(void, gtk_range_set_range, (void *, double, double)) X(void, gtk_range_set_increments, (void *, double, double)) X(void, gtk_range_set_value, (void *, double)) X(double, gtk_range_get_value, (void *)) \
  X(void *, gtk_progress_bar_new, (void)) X(void, gtk_progress_bar_set_fraction, (void *, double)) X(void, gtk_progress_bar_pulse, (void *)) \
  X(void *, gtk_scrolled_window_new, (void)) X(void, gtk_scrolled_window_set_child, (void *, void *)) X(void, gtk_scrolled_window_set_policy, (void *, int, int)) X(void *, gtk_scrolled_window_get_vadjustment, (void *)) X(void *, gtk_scrolled_window_get_hadjustment, (void *)) X(double, gtk_adjustment_get_value, (void *)) X(void, gtk_adjustment_configure, (void *, double, double, double, double, double, double)) \
  X(unsigned long, gtk_drawing_area_get_type, (void)) X(void, gtk_drawing_area_set_draw_func, (void *, void (*)(void *, void *, int, int, void *), void *, void *)) \
  X(void *, gtk_picture_new_for_paintable, (void *)) X(void, gtk_picture_set_paintable, (void *, void *)) X(void, gtk_picture_set_can_shrink, (void *, int)) X(void, gtk_picture_set_content_fit, (void *, int)) X(void *, gdk_memory_texture_new, (int, int, int, void *, size_t)) X(void *, g_bytes_new, (const void *, size_t)) X(void, g_bytes_unref, (void *)) \
  X(void *, gtk_gesture_click_new, (void)) X(void *, gtk_event_controller_motion_new, (void)) X(void *, gtk_event_controller_key_new, (void)) X(void *, gtk_event_controller_focus_new, (void)) X(void, gtk_widget_add_controller, (void *, void *)) \
  X(void, gtk_accessible_update_property, (void *, int, ...)) X(void *, gtk_settings_get_default, (void)) X(void *, gdk_display_get_default, (void)) X(unsigned, gtk_widget_add_tick_callback, (void *, int (*)(void *, void *, void *), void *, void *)) X(void, gtk_widget_remove_tick_callback, (void *, unsigned)) X(int64_t, gdk_frame_clock_get_frame_time, (void *)) \
  X(void, cairo_move_to, (void *, double, double)) X(void, cairo_line_to, (void *, double, double)) X(void, cairo_curve_to, (void *, double, double, double, double, double, double)) X(void, cairo_close_path, (void *)) X(void, cairo_new_path, (void *)) X(void, cairo_new_sub_path, (void *)) X(void, cairo_arc, (void *, double, double, double, double, double)) \
  X(void, cairo_rectangle, (void *, double, double, double, double)) X(void, cairo_save, (void *)) X(void, cairo_restore, (void *)) X(void, cairo_translate, (void *, double, double)) X(void, cairo_rotate, (void *, double)) X(void, cairo_scale, (void *, double, double)) \
  X(void, cairo_set_source, (void *, void *)) X(void *, cairo_pattern_create_linear, (double, double, double, double)) X(void, cairo_pattern_add_color_stop_rgba, (void *, double, double, double, double, double)) X(void, cairo_pattern_destroy, (void *)) X(void, cairo_path_extents, (void *, double *, double *, double *, double *)) \
  X(void, cairo_fill_preserve, (void *)) X(void, cairo_stroke, (void *)) X(void, cairo_set_line_width, (void *, double)) X(void, cairo_set_line_cap, (void *, int)) X(void, cairo_set_line_join, (void *, int)) X(void, cairo_select_font_face, (void *, const char *, int, int)) X(void, cairo_set_font_size, (void *, double)) X(void, cairo_text_extents, (void *, const char *, double[6])) X(void, cairo_show_text, (void *, const char *))
#define X(gives, name, takes) gives (*name) takes;
static struct { GK_CALLS(X) } gk;
#undef X
static struct { void *frame, *whole, *under, *looks; unsigned frames; int64_t before; } gk_now;
//// gk_find
/* Gives why GTK cannot be used, or nothing. */
static const char *gk_find(void) {
#ifdef __linux__
  void *library = dlopen("libgtk-4.so.1", RTLD_NOW);
  if (!library) return "This program shows its screen with GTK 4 here, which is not on this system. Install the package libgtk-4-1 (Debian, Ubuntu) or gtk4 (Fedora, Arch).\n";
#define X(gives, name, takes) if (!(*(void **)&gk.name = dlsym(library, #name))) return "This program shows its screen with GTK 4 here, which is too old on this system.\n";
  GK_CALLS(X)
#undef X
  return 0;
#else
  return layer == 5 ? "This program shows its screen with the controls of macOS, which Lidra cannot use yet.\n" : "This program is for a phone, and this system cannot show it.\n";
#endif
}
//// gk_open
static gk_view *gk_of(nt_made *made) { return made->view; }
static char *gk_words(const text *words) {
  char *made = room_for(0, 1, (words ? words->size : 0) + 1, 0);
  if (words) memcpy(made, words->at, words->size);
  made[words ? words->size : 0] = 0;
  return made;
}
static void gk_on(void *what, const char *name, void *call, nt_made *made) { gk.g_signal_connect_data(what, name, (void (*)(void))call, made ? (void *)(intptr_t)made->id : 0, 0, 0); }
#define GK_ID(given) ((int)(intptr_t)(given))
/* What holds others puts each where the shared part said. */
static int gk_mode(void *widget) { return 2; }
static void gk_measure(void *widget, int down, int given, int *least, int *own, int *base, int *base_own) {
  nt_made *made = gk.g_object_get_data(widget, "holds");
  *least = *own = !made ? 0 : down ? made->tall : made->wide;
  if (made && !tt_most(made->wide, made->tall)) *least = 0, *own = down ? made->h : made->w;
}
static void gk_allocate(void *widget, int wide, int tall, int base) {
  for (void *one = gk.gtk_widget_get_first_child(widget); one; one = gk.gtk_widget_get_next_sibling(one)) {
    nt_made *made = gk.g_object_get_data(one, "made");
    int unused;
    gk.gtk_widget_measure(one, 0, -1, &unused, &unused, 0, 0);
    gk_box at = {0, 0, wide, tall};
    if (made) at = (gk_box){made->x, made->y, made->w, made->h};
    gk.gtk_widget_size_allocate(one, &at, -1);
  }
}
static void *gk_holder(nt_made *made) {
  void *box = gk.gtk_box_new(1, 0);
  gk.gtk_widget_set_layout_manager(box, gk.gtk_custom_layout_new(gk_mode, gk_measure, gk_allocate));
  gk.g_object_set_data(box, "holds", made);
  return box;
}
static void gk_name(void *widget, const text *words) {
  char *name = gk_words(words);
  gk.gtk_accessible_update_property(widget, 4, name, -1);
  free(name);
}

/* ---- What the person does ---- */

static void gk_pressed(void *button, void *id) { nt_pressed(GK_ID(id), 0); }
static int gk_switched(void *widget, int on, void *id) {
  tt_el *el = tt_find(nt_now->win, GK_ID(id));
  if (el && el->made && !gk_of(el->made)->sets && tt_yes(el->holds, "on") != (on != 0)) nt_pressed(GK_ID(id), 0);
  return false;
}
static void gk_typed(void *entry, void *id) {
  tt_el *el = tt_find(nt_now->win, GK_ID(id));
  if (el && el->made && !gk_of(el->made)->sets) nt_typed(GK_ID(id), gk.gtk_editable_get_text(entry));
}
static void gk_entered(void *entry, void *id) { nt_entered(GK_ID(id)); }
static void gk_slid(void *range, void *id) {
  tt_el *el = tt_find(nt_now->win, GK_ID(id));
  if (el && el->made && !gk_of(el->made)->sets) nt_slid(GK_ID(id), gk.gtk_range_get_value(range));
}
static void gk_tabbed(void *button, void *id) { nt_linked(GK_ID(id), GK_ID(gk.g_object_get_data(button, "at"))); }
static void gk_picked(void *list, void *unused, void *id) {
  tt_el *el = tt_find(nt_now->win, GK_ID(id));
  if (!el || !el->made || gk_of(el->made)->sets) return;
  const char *words = gk.gtk_string_list_get_string(gk_of(el->made)->list, gk.gtk_drop_down_get_selected(list));
  if (words) nt_chose(GK_ID(id), words);
}
static void gk_dated(void *calendar, void *id) {
  tt_el *el = tt_find(nt_now->win, GK_ID(id));
  if (!el || !el->made || gk_of(el->made)->sets) return;
  void *day = gk.gtk_calendar_get_date(calendar);
  char *words = gk.g_date_time_format(day, "%Y-%m-%d");
  nt_chose(GK_ID(id), words);
  gk.g_free(words), gk.g_date_time_unref(day);
  gk.gtk_menu_button_popdown(gk_of(el->made)->box);
}
static void gk_scrolled(void *unused, void *id) {
  tt_el *el = tt_find(nt_now->win, GK_ID(id));
  if (!el || !el->made || gk_of(el->made)->sets) return;
  void *bars = gk_of(el->made)->box;
  nt_scrolled(GK_ID(id), gk.gtk_adjustment_get_value(gk.gtk_scrolled_window_get_hadjustment(bars)), gk.gtk_adjustment_get_value(gk.gtk_scrolled_window_get_vadjustment(bars)));
}
static void gk_goes_back(void *unused, void *id) { nt_back(); }
static void gk_beside(void *gesture, int times, double x, double y, void *id) { nt_back(); }
static void gk_touched(void *gesture, int times, double x, double y, void *id) { nt_touched(GK_ID(id), x, y); }
static void gk_moved(void *hears, double x, double y, void *id) { nt_now->pointer = true, nt_now->pointer_x = x, nt_now->pointer_y = y; }
static void gk_left(void *hears, void *id) { nt_now->pointer = false; }
static void gk_in(void *hears, void *id) { nt_focused(GK_ID(id), true); }
static void gk_out(void *hears, void *id) { nt_focused(GK_ID(id), false); }
static int gk_link(void *label, const char *to, void *id) {
  nt_linked(GK_ID(id), atoi(to));
  return true;
}
static int gk_key(void *hears, unsigned key, unsigned code, unsigned held, void *unused) {
  static const struct { unsigned from; int to; } names[] = {{0xff52, TT_UP}, {0xff54, TT_DOWN}, {0xff51, TT_LEFT}, {0xff53, TT_RIGHT}, {0xff50, TT_HOME}, {0xff57, TT_LAST}, {0xff55, TT_PAGE_UP}, {0xff56, TT_PAGE_DOWN}, {0xffff, TT_DELETE}, {0xff08, TT_BACKSPACE}, {0xff0d, TT_ENTER}, {0xff09, TT_TAB}, {0xff1b, TT_ESCAPE}};
  int known = key >= 0xffbe && key <= 0xffc9 ? TT_F1 + (int)(key - 0xffbe) : key < 0x7f || (key >= 0xa0 && key < 0x100) ? (int)key : key >> 24 == 1 ? (int)(key & 0xffffff) : 0;
  for (int i = 0; i < 13; i++) known = names[i].from == key ? names[i].to : known;
  if (known >= 'A' && known <= 'Z') known += 32;
  if (known && nt_key(known, (held & 1 ? TT_SHIFT : 0) | (held & 8 ? TT_ALT : 0) | (held & 4 ? TT_CONTROL : 0) | (held & 1 << 26 ? TT_COMMAND : 0))) return true;
  return (key == 0xff1b || (key == 0xff51 && held & 8)) && nt_back();
}

/* ---- Views ---- */

static void gk_make(nt_made *made) {
  gk_view *it = room_for(0, sizeof *it, 1, 0);
  *it = (gk_view){.kind = made->kind};
  made->view = it;
  switch (made->kind) {
    case TT_WORDS: case TT_PROSE:
      it->widget = it->label = gk.gtk_label_new("");
      gk.gtk_label_set_wrap(it->label, true), gk.gtk_label_set_wrap_mode(it->label, 2), gk.gtk_label_set_xalign(it->label, 0);
      gk_on(it->label, "activate-link", gk_link, made);
      break;
    case TT_READOUT:
      it->widget = gk.gtk_box_new(1, 0);
      it->label = gk.gtk_label_new(""), it->title = gk.gtk_label_new("");
      gk.gtk_label_set_xalign(it->label, 0), gk.gtk_label_set_xalign(it->title, 0);
      gk.gtk_label_set_wrap(it->title, true), gk.gtk_label_set_wrap_mode(it->title, 2);
      gk.gtk_widget_add_css_class(it->title, "title-2");
      gk.gtk_box_append(it->widget, it->label), gk.gtk_box_append(it->widget, it->title);
      break;
    case TT_BUTTON: case TT_MENU:
      it->widget = gk.gtk_button_new();
      gk_on(it->widget, "clicked", gk_pressed, made);
      break;
    case TT_TILE:
      it->widget = gk.gtk_button_new(), it->inner = gk_holder(made);
      gk.gtk_button_set_child(it->widget, it->inner);
      gk.gtk_widget_add_css_class(it->widget, "tile");
      gk_on(it->widget, "clicked", gk_pressed, made);
      break;
    case TT_TOGGLE:
      it->widget = gk.gtk_box_new(0, 12);
      it->box = gk.gtk_switch_new(), it->label = gk.gtk_label_new("");
      gk.g_object_set(it->box, "valign", 3, (void *)0);
      gk.gtk_box_append(it->widget, it->box), gk.gtk_box_append(it->widget, it->label);
      gk_on(it->box, "state-set", gk_switched, made);
      break;
    case TT_FIELD:
      it->widget = gk.gtk_box_new(1, 2);
      it->label = gk.gtk_label_new(""), it->box = gk.gtk_entry_new();
      gk.gtk_label_set_xalign(it->label, 0);
      gk.gtk_box_append(it->widget, it->label), gk.gtk_box_append(it->widget, it->box);
      gk_on(it->box, "changed", gk_typed, made), gk_on(it->box, "activate", gk_entered, made);
      void *focus = gk.gtk_event_controller_focus_new();
      gk_on(focus, "enter", gk_in, made), gk_on(focus, "leave", gk_out, made);
      gk.gtk_widget_add_controller(it->box, focus);
      break;
    case TT_SLIDER:
      it->widget = gk.gtk_box_new(1, 2);
      it->label = gk.gtk_label_new(""), it->box = gk.gtk_scale_new_with_range(0, 0, 1, 0.01);
      gk.gtk_label_set_xalign(it->label, 0), gk.gtk_scale_set_draw_value(it->box, true);
      gk.gtk_box_append(it->widget, it->label), gk.gtk_box_append(it->widget, it->box);
      gk_on(it->box, "value-changed", gk_slid, made);
      break;
    case TT_TABS:
      it->widget = gk.gtk_box_new(0, 0);
      gk.gtk_box_set_homogeneous(it->widget, true);
      break;
    case TT_CHOICE: case TT_DAY:
      it->widget = gk.gtk_box_new(1, 2), it->label = gk.gtk_label_new("");
      gk.gtk_label_set_xalign(it->label, 0);
      it->box = made->kind == TT_CHOICE ? gk.gtk_drop_down_new_from_strings(0) : gk.gtk_menu_button_new();
      gk.gtk_box_append(it->widget, it->label), gk.gtk_box_append(it->widget, it->box);
      if (made->kind == TT_CHOICE) {
        /* Left to itself, it is named for what is chosen. */
        gk.gtk_accessible_update_relation(it->box, 10, it->label, (void *)0, -1);
        gk_on(it->box, "notify::selected", gk_picked, made);
        break;
      }
      void *over = gk.gtk_popover_new();
      it->list = gk.gtk_calendar_new();
      gk.gtk_popover_set_child(over, it->list), gk.gtk_menu_button_set_popover(it->box, over);
      gk_on(it->list, "day-selected", gk_dated, made);
      break;
    case TT_PROGRESS:
      it->widget = gk.gtk_box_new(1, 6);
      it->label = gk.gtk_label_new(""), it->box = gk.gtk_progress_bar_new();
      gk.gtk_label_set_xalign(it->label, 0);
      gk.gtk_box_append(it->widget, it->label), gk.gtk_box_append(it->widget, it->box);
      break;
    case TT_PICTURE:
      it->widget = gk.gtk_picture_new_for_paintable(0);
      gk.gtk_picture_set_can_shrink(it->widget, true), gk.gtk_picture_set_content_fit(it->widget, 2);
      break;
    case TT_DRAWING:
      it->widget = gk.g_object_new(gk.gtk_drawing_area_get_type(), "accessible-role", 20, (void *)0);
      void *press = gk.gtk_gesture_click_new(), *moves = gk.gtk_event_controller_motion_new();
      gk_on(press, "released", gk_touched, made), gk_on(moves, "motion", gk_moved, made), gk_on(moves, "leave", gk_left, made);
      gk.gtk_widget_add_controller(it->widget, press), gk.gtk_widget_add_controller(it->widget, moves);
      break;
    case TT_PAGE: case TT_SHEET: case TT_SCROLL: case TT_FEED: case TT_POPUP:
      it->widget = gk.gtk_box_new(1, 0), it->box = gk.gtk_scrolled_window_new(), it->inner = gk_holder(made);
      if (made->kind == TT_PAGE || made->kind == TT_SHEET) {
        it->bar = gk.gtk_box_new(0, 8), it->back = gk.gtk_button_new(), it->title = gk.gtk_label_new("");
        gk.g_object_set(it->bar, "height-request", 56, "margin-start", 16, "margin-end", 16, (void *)0);
        gk.g_object_set(it->back, "valign", 3, (void *)0);
        gk.gtk_button_set_icon_name(it->back, made->kind == TT_PAGE ? "go-previous-symbolic" : "window-close-symbolic");
        gk.gtk_accessible_update_property(it->back, 4, made->kind == TT_PAGE ? "Back" : "Close", -1);
        gk.gtk_widget_add_css_class(it->title, "title-2");
        gk.gtk_box_append(it->bar, it->back), gk.gtk_box_append(it->bar, it->title), gk.gtk_box_append(it->widget, it->bar);
        gk_on(it->back, "clicked", gk_goes_back, made);
      }
      gk.gtk_scrolled_window_set_policy(it->box, 2, 1);
      gk.gtk_widget_set_vexpand(it->box, true), gk.gtk_widget_set_hexpand(it->box, true);
      gk.gtk_scrolled_window_set_child(it->box, it->inner);
      gk.gtk_box_append(it->widget, it->box);
      gk_on(gk.gtk_scrolled_window_get_vadjustment(it->box), "value-changed", gk_scrolled, made);
      gk_on(gk.gtk_scrolled_window_get_hadjustment(it->box), "value-changed", gk_scrolled, made);
      if (made->kind == TT_SHEET || made->kind == TT_POPUP) {
        void *beside = gk.gtk_gesture_click_new();
        it->scrim = gk.g_object_ref_sink(gk.gtk_box_new(1, 0));
        if (made->kind == TT_SHEET) gk.gtk_widget_add_css_class(it->scrim, "scrim");
        gk_on(beside, "pressed", gk_beside, made);
        gk.gtk_widget_add_controller(it->scrim, beside);
      }
      break;
    default: it->widget = it->inner = gk_holder(made);
  }
  gk.g_object_ref_sink(it->widget);
  gk.g_object_set_data(it->widget, "made", made);
}
static void gk_out_of(void *widget) {
  void *up = gk.gtk_widget_get_parent(widget);
  if (up) gk.gtk_box_remove(up, widget);
}
static void gk_let(gk_view *it) {
  for (int i = 0; i < it->count; i++) free(it->words[i]);
  free(it->words), free(it->steps);
  it->words = 0, it->steps = 0, it->count = 0;
}
static void gk_gone(nt_made *made) {
  gk_view *it = gk_of(made);
  gk.g_object_set_data(it->widget, "made", 0);
  if (it->inner) gk.g_object_set_data(it->inner, "holds", 0);
  while (it->inner && gk.gtk_widget_get_first_child(it->inner)) gk.gtk_box_remove(it->inner, gk.gtk_widget_get_first_child(it->inner));
  gk_out_of(it->widget);
  if (it->scrim) gk_out_of(it->scrim), gk.g_object_unref(it->scrim);
  gk.g_object_unref(it->widget);
  if (it->style) gk.g_object_unref(it->style);
  gk_let(it), free(it);
}
/* One more that can be chosen: a tab, or a line of a list. */
static void gk_offers(nt_made *made, const char *words) {
  gk_view *it = gk_of(made);
  if (made->kind == TT_CHOICE) {
    if (words) gk.gtk_string_list_append(it->list, words);
    else gk.gtk_drop_down_set_model(it->box, it->list = gk.gtk_string_list_new(0)), gk.g_object_unref(it->list);
    return;
  }
  if (!words) {
    while (gk.gtk_widget_get_first_child(it->widget)) gk.gtk_box_remove(it->widget, gk.gtk_widget_get_first_child(it->widget));
    it->many = 0;
    return;
  }
  void *tab = gk.g_object_new(gk.gtk_button_get_type(), "accessible-role", 64, (void *)0), *label = gk.gtk_label_new(words);
  it->list = gk.gtk_box_new(1, 4), gk.g_object_set(it->list, "valign", 3, (void *)0);
  gk.gtk_box_append(it->list, label), gk.gtk_button_set_child(tab, it->list);
  gk.gtk_accessible_update_property(tab, 4, words, -1);
  gk.g_object_set_data(tab, "at", (void *)(intptr_t)it->many++);
  gk_on(tab, "clicked", gk_tabbed, made);
  gk.gtk_box_append(it->widget, tab);
}
/* A day such as 2026-12-26, or none. */
static void gk_day(gk_view *it, const char *words) {
  int year, month, day;
  gk.gtk_menu_button_set_label(it->box, *words ? words : "Choose a day");
  if (sscanf(words, "%d-%d-%d", &year, &month, &day) != 3) return;
  void *date = gk.g_date_time_new_utc(year, month, day, 0, 0, 0);
  if (date) gk.gtk_calendar_select_day(it->list, date), gk.g_date_time_unref(date);
}
static void gk_says(nt_made *made, char what, text *words) {
  gk_view *it = gk_of(made);
  char *said = gk_words(words);
  it->sets = true;
  if (what == 'h') gk.gtk_widget_set_tooltip_text(it->widget, words ? said : 0);
  else if (what == 'c') gk_offers(made, words ? said : 0);
  else if (what == 'd') gk_day(it, said);
  else if (what == 't') {
    int at = gk.gtk_editable_get_position(it->box);
    bool end = at >= (int)strlen(gk.gtk_editable_get_text(it->box));
    gk.gtk_editable_set_text(it->box, said), gk.gtk_editable_set_position(it->box, end ? -1 : at);
  } else if (what == 'w') {
    if (it->title) gk.gtk_label_set_text(it->title, said);
    else gk.gtk_label_set_text(it->label, said);
    if (made->kind == TT_PROSE) gk_let(it);
  } else if (made->kind == TT_BUTTON || made->kind == TT_MENU) gk.gtk_button_set_label(it->widget, said);
  else {
    if (it->label) gk.gtk_label_set_text(it->label, said);
    gk_name(it->box ? it->box : it->widget, words);
  }
  it->sets = false;
  free(said);
}
static void gk_number(nt_made *made, char what, double value) {
  gk_view *it = gk_of(made);
  static const char *const tones[] = {0, "suggested-action", "flat", "destructive-action"};
  it->sets = true;
  if (what == 'k' && made->kind == TT_BUTTON)
    for (int i = 1; i < 4; i++) (i == (int)value ? gk.gtk_widget_add_css_class : gk.gtk_widget_remove_css_class)(it->widget, tones[i]);
  else if (what == 'o' && made->kind == TT_TOGGLE) gk.g_object_set(it->box, "active", (int)value, "state", (int)value, (void *)0);
  else if (what == 'o' && made->kind == TT_CHOICE) gk.gtk_drop_down_set_selected(it->box, value);
  else if (what == 'o' && made->kind == TT_TABS)
    for (void *tab = gk.gtk_widget_get_first_child(it->widget); tab; tab = gk.gtk_widget_get_next_sibling(tab)) {
      bool on = GK_ID(gk.g_object_get_data(tab, "at")) == (int)value;
      gk.gtk_accessible_update_state(tab, 7, on, -1);
      (on ? gk.gtk_widget_remove_css_class : gk.gtk_widget_add_css_class)(tab, "flat");
    }
  else if (what == 'i') {
    static const int purposes[] = {0, 6, 3, 4, 5, 8};
    gk.g_object_set(it->box, "visibility", value != 5, "input-purpose", purposes[(int)value], (void *)0);
  } else if (what == 'a') gk.g_object_set_data(it->box, "least", (void *)(intptr_t)(value * 1000));
  else if (what == 'z') {
    double least = (intptr_t)gk.g_object_get_data(it->box, "least") / 1000.0, step = value - least >= 10 ? 1 : (value - least) / 100;
    gk.gtk_range_set_range(it->box, least, value), gk.gtk_range_set_increments(it->box, step, step * 10), gk.gtk_scale_set_digits(it->box, step < 1 ? 2 : 0);
  } else if (what == 'v' && made->kind == TT_SLIDER) gk.gtk_range_set_value(it->box, value);
  else if (what == 'v' && value < 0) gk.gtk_progress_bar_pulse(it->box);
  else if (what == 'v') gk.gtk_progress_bar_set_fraction(it->box, value);
  else if (what == 'b') gk.gtk_widget_set_visible(it->back, value != 0);
  else if (what == 'd') gk.gtk_scrolled_window_set_policy(it->box, value ? 1 : 2, value == 1 ? 2 : 1);
  else if (what == 'y') {
    /* All of it at once, since GTK has not laid out the new rows yet. */
    int view = tt_most(made->h - made->first, 1);
    gk.gtk_adjustment_configure(gk.gtk_scrolled_window_get_vadjustment(it->box), value, 0, tt_most(made->tall, view), 40, view, view);
  }
  it->sets = false;
}
static text *gk_color(text *to, const char *name, int color) {
  char some[60];
  snprintf(some, sizeof some, "%s: #%06x; ", name, color);
  return text_say(to, some);
}
static text *gk_letters(text *css, const nt_look *look) {
  char some[120];
  if (look->ink >= 0) css = gk_color(css, "color", look->ink);
  if (look->letter) snprintf(some, sizeof some, "font-size: %.1fpx; ", look->letter), css = text_say(css, some);
  if (look->weight) snprintf(some, sizeof some, "font-weight: %d; ", look->weight), css = text_say(css, some);
  return css;
}
/* @spec NATIVE-010, NATIVE-011 */
static void gk_wear(nt_made *made, const nt_look *look) {
  void *widget = made == &nt_now->root ? gk_now.under : gk_of(made)->widget;
  void **style = made == &nt_now->root ? &gk_now.looks : &gk_of(made)->style;
  char some[300];
  text *css = gk_letters(text_say(text_room(100), "* { "), look);
  bool leaf = made->kind == TT_WORDS || made->kind == TT_PROSE || made->kind == TT_READOUT || made->kind == TT_BUTTON || made->kind == TT_FIELD || made->kind == TT_MENU || made->kind == TT_SLIDER || made->kind == TT_PROGRESS || made->kind == TT_TOGGLE || made->kind >= TT_TABS;
  if (look->fill >= 0) {
    if (look->fill == look->end) css = text_say(gk_color(css, "background-color", look->fill), "background-image: none; ");
    else snprintf(some, sizeof some, "background-image: linear-gradient(%.1fdeg, #%06x, #%06x); ", look->slant, look->fill, look->end), css = text_say(css, some);
    if (made->kind == TT_BUTTON) css = text_say(css, "box-shadow: none; border-color: transparent; ");
  }
  if (look->edge >= 0) snprintf(some, sizeof some, "border: %dpx solid #%06x; ", look->line, look->edge), css = text_say(css, some);
  if (look->corner > 0) snprintf(some, sizeof some, "border-radius: %.1fpx; ", look->corner), css = text_say(css, some);
  if (look->shade) css = text_say(css, look->shade == 2 ? "box-shadow: 0 4px 16px rgba(0,0,0,0.3); " : "box-shadow: 0 2px 6px rgba(0,0,0,0.2); ");
  if (leaf && (look->across || look->down)) snprintf(some, sizeof some, "padding: %dpx %dpx; ", look->down, look->across), css = text_say(css, some);
  if (!leaf && made->kind != TT_ROOT) css = text_say(css, "padding: 0; ");
  if (look->turn || look->scale != 1) snprintf(some, sizeof some, "transform: rotate(%.2fdeg) scale(%.4f); ", look->turn, look->scale), css = text_say(css, some);
  css = text_say(css, "}");
  if (!*style) *style = gk.gtk_css_provider_new(), gk.gtk_style_context_add_provider(gk.gtk_widget_get_style_context(widget), *style, 700);
  gk.gtk_css_provider_load_from_data(*style, css->at, css->size);
  drop(css);
  gk.gtk_widget_set_opacity(widget, look->shown);
}
static void gk_phrase(nt_made *made, text *words, const nt_look *look, int link) {
  gk_view *it = gk_of(made);
  /* What was said so far is kept as marked words, and set anew with each stretch. */
  text *all = it->count ? text_say(text_room(0), it->words[0]) : text_room(0);
  char some[80];
  if (link >= 0) snprintf(some, sizeof some, "<a href=\"%d\">", link), all = text_say(all, some);
  if (look) {
    all = text_say(all, "<span");
    if (look->ink >= 0) snprintf(some, sizeof some, " color=\"#%06x\"", look->ink), all = text_say(all, some);
    if (look->fill >= 0) snprintf(some, sizeof some, " background=\"#%06x\"", look->fill), all = text_say(all, some);
    if (look->weight) snprintf(some, sizeof some, " weight=\"%d\"", look->weight), all = text_say(all, some);
    if (look->letter) snprintf(some, sizeof some, " size=\"%dpt\"", (int)(look->letter * 0.75)), all = text_say(all, some);
    all = text_say(all, ">");
  }
  for (int64_t i = 0; i < words->size; i++) all = words->at[i] == '<' ? text_say(all, "&lt;") : words->at[i] == '&' ? text_say(all, "&amp;") : text_put(all, words->at + i, 1);
  if (look) all = text_say(all, "</span>");
  if (link >= 0) all = text_say(all, "</a>");
  char *whole = gk_words(all);
  drop(all), gk_let(it);
  it->words = room_for(0, sizeof(char *), 1, 0), it->words[0] = whole, it->count = 1;
  gk.gtk_label_set_markup(it->label, whole);
}
static void gk_order(nt_made *up, nt_made **in, int count) {
  void *box = up == &nt_now->root ? gk_now.under : up == &nt_now->over_page ? gk_now.whole : gk_of(up)->inner, *last = up == &nt_now->over_page ? gk_now.under : 0;
  if (!box) return;
  for (void *one = gk.gtk_widget_get_first_child(box), *next; one; one = next) {
    bool kept = one == gk_now.under;
    next = gk.gtk_widget_get_next_sibling(one);
    for (int i = 0; i < count && !kept; i++) kept = one == gk_of(in[i])->widget || one == gk_of(in[i])->scrim;
    if (!kept) gk.gtk_box_remove(box, one);
  }
  for (int i = 0; i < count; i++) {
    void *each[] = {gk_of(in[i])->scrim, gk_of(in[i])->widget};
    for (int e = 0; e < 2; e++) {
      if (!each[e]) continue;
      if (gk.gtk_widget_get_parent(each[e]) != box) gk_out_of(each[e]), gk.gtk_box_append(box, each[e]);
      gk.gtk_box_reorder_child_after(box, each[e], last);
      last = each[e];
    }
  }
}
static int gk_room(nt_made *made, char what, int given) {
  if (what == 'b') return 56;
  int least = 0, own = 0;
  gk.gtk_widget_measure(gk_of(made)->widget, what == 't', what == 't' ? given : -1, &least, &own, 0, 0);
  if (what != 'n') return own;
  return least;
}
static void gk_place(nt_made *made) {
  gk_view *it = gk_of(made);
  if (it->inner) gk.gtk_widget_queue_resize(it->inner);
  void *up = gk.gtk_widget_get_parent(it->widget);
  if (up) gk.gtk_widget_queue_allocate(up);
}

/* ---- Drawings ---- */

static void gk_source(void *on, const double *at, double left, double top, double right, double bottom) {
  double turn = (at[2] - 90) * 3.14159265358979 / 180, wide = right - left, tall = bottom - top;
  double reach = (fabs(wide * cos(turn)) + fabs(tall * sin(turn))) / 2, x = (left + right) / 2, y = (top + bottom) / 2;
  void *made = gk.cairo_pattern_create_linear(x - cos(turn) * reach, y - sin(turn) * reach, x + cos(turn) * reach, y + sin(turn) * reach);
  for (int i = 0; i < 2; i++) {
    uint32_t color = at[i];
    gk.cairo_pattern_add_color_stop_rgba(made, i, (color >> 16 & 255) / 255.0, (color >> 8 & 255) / 255.0, (color & 255) / 255.0, (color >> 24) / 255.0);
  }
  gk.cairo_set_source(on, made);
  gk.cairo_pattern_destroy(made);
}
static void gk_paints(void *area, void *on, int wide, int tall, void *given) {
  gk_view *it = given;
  double paint[3] = {0}, box[4];
  for (const double *at = it->steps, *end = at + it->count; at && at < end;)
    switch ((int)*at++) {
      case '(':
        gk.cairo_save(on);
        gk.cairo_translate(on, at[0] + at[2], at[1] + at[3]), gk.cairo_rotate(on, at[4] * 3.14159265358979 / 180), gk.cairo_scale(on, at[5], at[5]), gk.cairo_translate(on, -at[0], -at[1]);
        at += 6;
        break;
      case ')': gk.cairo_restore(on); break;
      case 'p': gk.cairo_new_path(on); break;
      case 'm': gk.cairo_move_to(on, at[0], at[1]), at += 2; break;
      case 'l': gk.cairo_line_to(on, at[0], at[1]), at += 2; break;
      case 'c': gk.cairo_curve_to(on, at[0], at[1], at[2], at[3], at[4], at[5]), at += 6; break;
      case 'z': gk.cairo_close_path(on); break;
      case 'o':
        gk.cairo_save(on);
        gk.cairo_translate(on, at[0] + at[2] / 2, at[1] + at[3] / 2), gk.cairo_scale(on, fmax(at[2], 0.001) / 2, fmax(at[3], 0.001) / 2), gk.cairo_arc(on, 0, 0, 1, 0, 6.28318530717959);
        gk.cairo_restore(on);
        at += 4;
        break;
      case 'r': {
        double r = fmin(at[4], fmin(at[2], at[3]) / 2), x = at[0], y = at[1], w = at[2], h = at[3], q = 1.5707963267949;
        if (r <= 0) gk.cairo_rectangle(on, x, y, w, h);
        else gk.cairo_new_sub_path(on), gk.cairo_arc(on, x + w - r, y + r, r, -q, 0), gk.cairo_arc(on, x + w - r, y + h - r, r, 0, q), gk.cairo_arc(on, x + r, y + h - r, r, q, 2 * q), gk.cairo_arc(on, x + r, y + r, r, 2 * q, 3 * q), gk.cairo_close_path(on);
        at += 5;
        break;
      }
      case 'f': memcpy(paint, at, sizeof paint), at += 3; break;
      case 'g': gk.cairo_path_extents(on, box, box + 1, box + 2, box + 3), gk_source(on, paint, box[0], box[1], box[2], box[3]), gk.cairo_fill_preserve(on); break;
      case 's':
        gk.cairo_path_extents(on, box, box + 1, box + 2, box + 3), gk_source(on, paint, box[0], box[1], box[2], box[3]);
        gk.cairo_set_line_width(on, *at++), gk.cairo_set_line_cap(on, 1), gk.cairo_set_line_join(on, 1), gk.cairo_stroke(on);
        break;
      case 't': {
        double size[6];
        gk.cairo_select_font_face(on, "sans-serif", 0, at[5] >= 600), gk.cairo_set_font_size(on, at[4]);
        gk.cairo_text_extents(on, it->words[(int)at[0]], size);
        gk_source(on, paint, at[1], at[2] - at[4], at[1] + size[4], at[2]);
        gk.cairo_move_to(on, at[1] - (at[3] == TT_MIDDLE ? size[4] / 2 : at[3] == TT_END ? size[4] : 0), at[2]), gk.cairo_show_text(on, it->words[(int)at[0]]);
        at += 6;
        break;
      }
      case 'i': at += 5; break;
    }
}
static void gk_draw(nt_made *made, const nt_sketch *what) {
  gk_view *it = gk_of(made);
  for (int i = 0; it->words && it->words[i]; i++) free(it->words[i]);
  free(it->words), free(it->steps);
  it->words = room_for(0, sizeof(char *), what->word_count + 1, 0), it->words[what->word_count] = 0;
  for (int i = 0; i < what->word_count; i++) it->words[i] = gk_words(what->words[i]);
  it->steps = room_for(0, sizeof(double), what->count + 1, 0), it->count = what->count;
  memcpy(it->steps, what->at, what->count * sizeof(double));
  gk.gtk_drawing_area_set_draw_func(it->widget, gk_paints, it, 0);
}
static void gk_picture(nt_made *made, const unsigned char *at, int wide, int tall) {
  if (!wide) return;
  void *bytes = gk.g_bytes_new(at, (size_t)wide * tall * 4), *picture = gk.gdk_memory_texture_new(wide, tall, 5, bytes, (size_t)wide * 4);
  void *shows = gk_of(made)->widget;
  if (made->kind == TT_TABS) {
    /* It stands above the name of the last tab. */
    shows = gk.gtk_picture_new_for_paintable(0);
    gk.g_object_set(shows, "width-request", 24, "height-request", 24, "halign", 3, (void *)0);
    gk.gtk_picture_set_can_shrink(shows, true), gk.gtk_picture_set_content_fit(shows, 1);
    gk.gtk_box_append(gk_of(made)->list, shows), gk.gtk_box_reorder_child_after(gk_of(made)->list, shows, 0);
  }
  gk.gtk_picture_set_paintable(shows, picture);
  gk.g_object_unref(picture), gk.g_bytes_unref(bytes);
}

/* ---- The window ---- */

static void gk_say(text *words) {
  static void *said;
  if (!said) said = gk.g_object_ref_sink(gk.gtk_label_new("")), gk.gtk_widget_add_css_class(said, "said"), gk.gtk_label_set_wrap(said, true);
  gk_out_of(said);
  if (!words) return;
  char *plain = gk_words(words);
  gk.gtk_label_set_text(said, plain);
  gk.g_object_set(said, "halign", 3, "valign", 2, (void *)0);
  gk.gtk_box_append(gk_now.whole, said);
  free(plain);
}
static void gk_ended(const char *words) {
  void *said = gk.gtk_label_new(words);
  gk.gtk_label_set_wrap(said, true);
  gk.g_object_set(said, "margin-start", 24, "margin-end", 24, (void *)0);
  gk.gtk_window_set_child(gk_now.frame, said);
  gk.gtk_window_present(gk_now.frame);
}
static void gk_title(text *words) {
  char *plain = gk_words(words);
  gk.gtk_window_set_title(gk_now.frame, plain);
  free(plain);
}
static void gk_theme(const int *now, bool own) {
  static void *all;
  text *css = text_say(text_room(400), ".title-2 { font-size: 20px; font-weight: 700; } .tile { padding: 0; } .scrim { background-color: rgba(0,0,0,0.4); } .said { background-color: #323232; color: #ffffff; border-radius: 8px; padding: 12px 16px; margin: 16px; } ");
  if (own) {
    css = gk_color(text_say(css, "window { "), "color", now[5]);
    css = gk_color(css, "background-color", now[0]);
    css = gk_color(css, "--accent-bg-color", now[3]);
    css = text_say(css, "} button.suggested-action, switch:checked, scale highlight, progressbar progress { background-image: none; ");
    css = gk_color(css, "background-color", now[3]);
    css = gk_color(css, "color", contrast(now[0], now[3]) > contrast(now[5], now[3]) ? now[0] : now[5]);
    css = text_say(css, "} ");
  }
  if (!all) all = gk.gtk_css_provider_new(), gk.gtk_style_context_add_provider_for_display(gk.gdk_display_get_default(), all, 600);
  gk.gtk_css_provider_load_from_data(all, css->at, css->size);
  drop(css);
}
static int gk_frame(void *widget, void *clock, void *unused) {
  int64_t now = gk.gdk_frame_clock_get_frame_time(clock);
  if (gk_now.before) nt_ticked((now - gk_now.before) / 1e6);
  gk_now.before = now;
  return true;
}
static void gk_frames(bool on) {
  gk_now.before = 0;
  if (on) gk_now.frames = gk.gtk_widget_add_tick_callback(gk_now.whole, gk_frame, 0, 0);
  else gk.gtk_widget_remove_tick_callback(gk_now.whole, gk_now.frames);
}
/* No other program here shows a picture of the app. */
static void gk_hides(bool on) {}
static void gk_later(int (*what)(void *), void *given) { gk.g_idle_add(what, given); }
static void gk_sized(void *widget, int wide, int tall, int base) {
  gk_allocate(widget, wide, tall, base);
}
static int gk_sizes(void *widget, void *clock, void *unused) {
  static const int none[4];
  int wide = 0, tall = 0;
  gk.g_object_get(gk_now.frame, "default-width", &wide, "default-height", &tall, (void *)0);
  if (wide > 0 && tall > 0 && !nt_now->over) nt_roomed(wide, tall, none);
  return true;
}
/* On a computer the size is kept, as the window layer keeps it.
   @spec NATIVE-041 */
static own_window gk_kept;
static int gk_closes(void *frame, void *unused) {
  int wide = 0, tall = 0;
  gk.gtk_window_get_default_size(frame, &wide, &tall);
  if (*gk_kept.kept && wide > 0 && tall > 0) {
    for (char *slash = gk_kept.kept + 1; (slash = strchr(slash, '/')); slash++) *slash = 0, mkdir(gk_kept.kept, 0700), *slash = '/';
    FILE *kept = fopen(gk_kept.kept, "w");
    if (kept) fprintf(kept, "%d %d %d\n", wide, tall, gk.gtk_window_is_maximized(frame) != 0), fclose(kept);
  }
  nt_closes();
  return false;
}
static int gk_shows(void *name) {
  static const int light[] = {0xfafafb, 0xffffff, 0xf0f0f1, 0x3584e4, 0xe01b24, 0x2e3436, 0x5e6568}, dark[] = {0x242424, 0x303030, 0x1e1e1e, 0x3584e4, 0xc01c28, 0xffffff, 0xb0b0b0};
  int is_dark = 0;
  gk.g_object_get(gk.gtk_settings_get_default(), "gtk-application-prefer-dark-theme", &is_dark, (void *)0);
  gk_now.frame = gk.gtk_window_new();
  int wide = 390, tall = 800, widest = 0;
  if (layer == 5) {
    gk_kept.name = text_of(((text *)name)->at, ((text *)name)->size - 1), window_kept(&gk_kept);
    FILE *kept = *gk_kept.kept ? fopen(gk_kept.kept, "r") : 0;
    if (!kept || fscanf(kept, "%d %d %d", &wide, &tall, &widest) != 3 || wide < 100 || tall < 100 || wide > 20000 || tall > 20000) wide = 1000, tall = 700, widest = 0;
    if (kept) fclose(kept);
    for (unsigned at = 0;; at++) {
      gk_box room;
      void *screen = gk.g_list_model_get_item(gk.gdk_display_get_monitors(gk.gdk_display_get_default()), at);
      if (!screen) break;
      gk.gdk_monitor_get_geometry(screen, &room), gk.g_object_unref(screen);
      if (at == 0) wide = tt_least(wide, room.w), tall = tt_least(tall, room.h);
    }
  }
  gk.gtk_window_set_default_size(gk_now.frame, wide, tall);
  if (widest) gk.gtk_window_maximize(gk_now.frame);
  gk_title(name);
  drop(name);
  gk_now.whole = gk_holder(&nt_now->over_page), gk_now.under = gk_holder(&nt_now->root);
  gk.gtk_box_append(gk_now.whole, gk_now.under);
  gk.gtk_window_set_child(gk_now.frame, gk_now.whole);
  gk_on(gk_now.frame, "close-request", gk_closes, 0);
  void *keys = gk.gtk_event_controller_key_new();
  gk_on(keys, "key-pressed", gk_key, 0);
  gk.gtk_widget_add_controller(gk_now.frame, keys);
  gk.gtk_widget_add_tick_callback(gk_now.whole, gk_sizes, 0, 0);
  nt_colored(light, dark, is_dark);
  gk.gtk_window_present(gk_now.frame);
  return false;
}
static void gk_open(text *name) {
  nt.make = gk_make, nt.gone = gk_gone, nt.words = gk_says, nt.number = gk_number, nt.phrase = gk_phrase, nt.wear = gk_wear, nt.order = gk_order, nt.room = gk_room, nt.place = gk_place;
  nt.draw = gk_draw, nt.picture = gk_picture, nt.say = gk_say, nt.title = gk_title, nt.theme = gk_theme, nt.frames = gk_frames, nt.hides = gk_hides, nt.later = gk_later, nt.ended = gk_ended;
  (void)nt_run;
  gk.g_idle_add(gk_shows, text_put(text_put(text_room(name->size + 1), name->at, name->size), "", 1));
}
//// gk_thread
static void *gk_thread(void *given) {
  _Atomic int *done = given;
  gk.gtk_disable_setlocale();
  bool well = gk.gtk_init_check();
  *done = well ? 1 : -1;
  if (well) gk.g_main_loop_run(gk.g_main_loop_new(0, 0));
  return 0;
}
//// open_phone
/* On a computer, an app for a phone opens in a window of a phone's size, to be tried. One
   for a native window has a window of its own size.
   @spec PHONE-009, NATIVE-041, NATIVE-043 */
static void open_phone(T_Crew crew, text *name, T_Option_Network net) {
#ifndef __wasm__
  static _Atomic int done;
  const char *why = gk_find();
  pthread_t made;
  if (!why) {
    if (pthread_create(&made, 0, gk_thread, (void *)&done)) raised(&nowhere, "this program could not start another task, because the system allows no more");
    pthread_detach(made);
    while (!done) poll(0, 0, 1);
    if (done < 0) why = "This program shows its screen on a display, and there is none here.\n";
  }
  if (why) fputs(why, stderr), exit(1);
  gtk_ends = gk.g_idle_add, atexit(gtk_rests);
  nt_run(crew);
  crew->shut = close_phone;
  last_words = phone_last_words;
  gk_open(name);
  nt_hear(nt_now, text_say(text_room(0), "{\"count\":0,\"what\":{\"Hello\":{\"address\":\"\"}}}"));
#endif
}
//// send_phone
static void send_phone(T_Crew crew, text *words) { nt.later(nt_takes, text_put(text_put(text_room(words->size + 1), words->at, words->size), "", 1)); (void)nt_run; }
//// has_phone
static bool has_phone(T_Crew crew) { return !nt_now->over; }
//// close_phone
static void close_phone(void *given) {
  last_words = 0;
  pthread_mutex_lock(&turns);
  nt_now->over = true;
  pthread_mutex_unlock(&turns);
}
//// phone_last_words
/* What the bug that ends the program said stays until the person closes the app. */
static void phone_last_words(const char *why, const char *purpose) {
  nt_now->over = true;
  nt.later(nt_parting, text_put(text_say(text_say(text_say(text_room(0), why), "\n\n"), purpose), "", 1));
  while (!nt_now->closed) poll(0, 0, 50);
  (void)nt_run;
}
