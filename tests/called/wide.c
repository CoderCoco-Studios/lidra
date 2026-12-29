/* Every kind of value, there and back. */
#include "wide.h"
#include <stdio.h>
#define T(words) wide_text_of(words)
#define SAME(what) if (!(what)) printf("differs: %s\n", #what)

static bool same(wide_text one, wide_text other) { return one.size == other.size && !memcmp(one.at, other.at, one.size) && !other.at[other.size]; }

int main(void) {
  int64_t five = 5, least = INT64_MIN;
  wide_email ann = T("ann@x.org");
  wide_weekday friday = WIDE_WEEKDAY_FRIDAY;
  wide_shape nowhere = {.kind = WIDE_SHAPE_NOWHERE}, circle = {WIDE_SHAPE_CIRCLE, {.circle = {{0.1, -0.0}, 1e300}}};
  wide_span span = {-1, 1};
  wide_tree leaf = {.name = T("leaf")};
  wide_all all = {
      true, INT64_MIN, T("-0.1234567890123456789012345678901234"), 1.0 / 3, {-128, -32768, INT32_MIN, 255, 65535, UINT32_MAX, UINT64_MAX, 0.1f},
      {"a\0b \xf0\x9f\x91\x8d", 8}, {(const uint8_t *)"\0\xff", 2}, ann, &ann, WIDE_COLOR_BLUE, {WIDE_SHAPE_BOTH, {.both = {&circle, &nowhere}}}, &span,
      {T("root"), {(wide_tree[]){leaf, leaf}, 2}, &leaf}, {(wide_text_int_entry[]){{T("2027-01-05"), 1}, {T("0001-01-01"), 2}}, 2},
      {(wide_color[]){WIDE_COLOR_GREEN, WIDE_COLOR_RED}, 2}, {(wide_color_text_list_entry[]){{WIDE_COLOR_RED, {(wide_text[]){T(""), T("x")}, 2}}}, 1},
      {(const int64_t *[]){&five, 0, &least}, 3}, T("2027-01-05T09:30:00.5Z"), T("09:30:00"), T("0.5"), &friday, {{&ann, 1}, &five}};
  wide_all *back = 0;
  wide_error *error = wide_same(all, &back);
  if (error) return printf("%s\n", error->message), 1;
  SAME(back->yes && back->whole == INT64_MIN && same(all.exact, back->exact) && back->near == 1.0 / 3);
  SAME(back->small.a == -128 && back->small.b == -32768 && back->small.c == INT32_MIN && back->small.d == 255 && back->small.e == 65535);
  SAME(back->small.f == UINT32_MAX && back->small.g == UINT64_MAX && back->small.h == 0.1f);
  SAME(same(all.words, back->words) && back->raw.count == 2 && back->raw.at[1] == 255);
  SAME(same(ann, back->email) && same(ann, *back->maybe_email) && back->color == WIDE_COLOR_BLUE);
  SAME(back->shape.kind == WIDE_SHAPE_BOTH && back->shape.both.one->circle.size == 1e300 && 1 / back->shape.both.one->circle.at.y < 0);
  SAME(back->shape.both.default_->kind == WIDE_SHAPE_NOWHERE && back->span->last == 1);
  SAME(back->tree.below.count == 2 && same(back->tree.below.at[1].name, leaf.name) && back->tree.first && !back->tree.first->first);
  SAME(back->days.count == 2 && same(back->days.at[1].key, T("0001-01-01")) && back->days.at[1].value == 2);
  SAME(back->colors.count == 2 && back->colors.at[0] == WIDE_COLOR_GREEN && back->by_color.at[0].value.at[1].size == 1);
  SAME(back->maybe.count == 3 && *back->maybe.at[0] == 5 && !back->maybe.at[1] && *back->maybe.at[2] == INT64_MIN);
  SAME(same(back->at, all.at) && same(back->noon, all.noon) && same(back->long_, all.long_) && *back->weekday == friday);
  SAME(back->page.items.count == 1 && *back->page.next == 5);
  wide_free(back);

  wide_text *said;
  all.email = T("nobody");
  error = wide_same(all, &back);
  printf("%d %s\n", error->kind == WIDE_EMAIL_HAS_AT, error->message);
  wide_free(error);
  all.email = ann, span.last = -2;
  error = wide_same(all, &back);
  printf("%d %s\n", error->kind == WIDE_SPAN_IN_ORDER, error->message);
  wide_free(error);
  span.last = 2, all.color = 7;
  error = wide_same(all, &back);
  printf("%d %s\n", error->kind == WIDE_BUG, error->message);
  wide_free(error);
  all.color = 0, all.colors = (wide_color_set){(wide_color[]){0, 0}, 2};
  error = wide_same(all, &back);
  printf("%d %s\n", error->kind == WIDE_BUG, error->message);
  wide_free(error);
  if ((error = wide_mail(ann, &said))) return 1;
  printf("%s\n", said->at);
  wide_free(said);
  printf("%lld %d %g %lld %s\n", (long long)wide_start.last, wide_shapes.at[2].path.kind, wide_shapes.at[1].circle.at.y, (long long)*wide_ages.at[0].value, wide_ages.at[1].key.at);
}
