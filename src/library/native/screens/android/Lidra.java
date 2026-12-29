// Lidra's part in an app on Android: it makes the phone's own controls, gives them what
// the shared part says, and reports what the person does. src/runtime/android.c calls it.
// docs/intent/native/native-design.md
package lidra;

import android.animation.TimeInterpolator;
import android.app.ActivityManager;
import android.content.Context;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.content.res.Configuration;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.LinearGradient;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.graphics.drawable.BitmapDrawable;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.provider.Settings;
import android.text.Editable;
import android.text.InputType;
import android.text.Layout;
import android.text.SpannableStringBuilder;
import android.text.Spanned;
import android.text.TextPaint;
import android.text.TextWatcher;
import android.text.method.LinkMovementMethod;
import android.text.style.AbsoluteSizeSpan;
import android.text.style.BackgroundColorSpan;
import android.text.style.ClickableSpan;
import android.text.style.ForegroundColorSpan;
import android.text.style.TypefaceSpan;
import android.util.TypedValue;
import android.view.Choreographer;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.MenuItem;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.widget.FrameLayout;
import android.widget.HorizontalScrollView;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;
import androidx.activity.OnBackPressedCallback;
import androidx.appcompat.app.AppCompatActivity;
import androidx.appcompat.view.ContextThemeWrapper;
import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat;
import androidx.core.widget.NestedScrollView;
import androidx.customview.widget.ExploreByTouchHelper;
import com.google.android.material.appbar.MaterialToolbar;
import com.google.android.material.bottomnavigation.BottomNavigationView;
import com.google.android.material.button.MaterialButton;
import com.google.android.material.color.DynamicColors;
import com.google.android.material.color.MaterialColors;
import com.google.android.material.datepicker.MaterialDatePicker;
import com.google.android.material.materialswitch.MaterialSwitch;
import com.google.android.material.progressindicator.LinearProgressIndicator;
import com.google.android.material.slider.Slider;
import com.google.android.material.snackbar.Snackbar;
import com.google.android.material.tabs.TabLayout;
import com.google.android.material.textfield.MaterialAutoCompleteTextView;
import com.google.android.material.textfield.TextInputEditText;
import com.google.android.material.textfield.TextInputLayout;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.time.Instant;
import java.time.LocalDate;
import java.time.ZoneOffset;
import java.time.format.DateTimeFormatter;
import java.time.format.FormatStyle;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.TimeZone;
import java.util.concurrent.BlockingQueue;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

/** What C does: all but the start tell it something that the person did. */
final class Program {
  static {
    System.loadLibrary("lidra");
  }

  /** `back` where the phone ended the app, and not the person. */
  static native void start(byte[] folder, byte[] passing, byte[] zone, boolean back, byte[] address);

  /** A link into the app was opened while the app ran. */
  static native void opened(byte[] address);

  static native void aside();

  static native void over();

  static native void roomed(int wide, int tall, int left, int top, int right, int bottom);

  static native void colored(int[] light, int[] dark, boolean isDark, boolean calm);

  static native void anew();

  static native void pressed(int id);

  static native void linked(int id, int link);

  static native void chose(int id, byte[] words);

  static native void typed(int id, byte[] words);

  static native void entered(int id);

  static native void focused(int id, boolean on);

  static native void held(int id, boolean on);

  static native void slid(int id, double value);

  static native void scrolled(int id, int across, int down);

  static native void touched(int id, double x, double y);

  static native void pointed(boolean on, double x, double y);

  static native void ticked(double passed);

  static native boolean back();

  static native void closes();

  static native void left();
}

/** The numbers that the shared part, in src/runtime/cells.c, has for kinds of elements. */
final class Kind {
  static final int ROOT = 0, WORDS = 2, PROSE = 3, READOUT = 4, BUTTON = 5, TOGGLE = 8, FIELD = 9, PAGE = 10, TILE = 11, SLIDER = 12;
  static final int PICTURE = 13, SCROLL = 16, SHEET = 17, MENU = 18, DRAWING = 20, FEED = 25, PROGRESS = 26, POPUP = 27;
  static final int TABS = 28, CHOICE = 29, DAY = 30;

  /** Whether its name stands in the frame around it. */
  static boolean framed(int kind) {
    return kind == FIELD || kind == CHOICE || kind == DAY;
  }
}

/** One view of an element, with what is to be known of it. */
final class Box {
  final int id, kind;
  int x, y, w, h, wide, tall, tone, over, takes, lines = 1;
  boolean put, sets, enters, worn;
  double least, most = 1;
  TimeInterpolator steps;
  /** The view itself, the one inside that has the value, its label, and what holds others. */
  View view, value, scrim;
  TextView label, words;
  Holder inner;
  Scroller scroller;
  MaterialToolbar bar;
  SpannableStringBuilder said;
  String hint;
  /** What can be chosen, with the pictures of tabs, and whether that is new. */
  final List<String> offers = new ArrayList<>();
  final Map<Integer, Bitmap> pictures = new HashMap<>();
  boolean anew;
  String day = "";
  /** What the control had before any look was put on it. */
  Drawable plain;
  int[] pads;

  Box(int id, int kind) {
    this.id = id;
    this.kind = kind;
  }
}

/** Puts each view where the shared part said. */
class Holder extends ViewGroup {
  final Box of;

  Holder(Context context, Box of) {
    super(context);
    this.of = of;
    setClipChildren(false);
  }

  static int px(double points) {
    return (int) Math.round(points * Calls.density);
  }

  @Override
  protected void onMeasure(int across, int down) {
    int wide = MeasureSpec.getMode(across) == MeasureSpec.EXACTLY ? MeasureSpec.getSize(across) : px(of.wide);
    int tall = MeasureSpec.getMode(down) == MeasureSpec.EXACTLY ? MeasureSpec.getSize(down) : px(of.tall);
    for (int i = 0; i < getChildCount(); i++) {
      View one = getChildAt(i);
      Object box = one.getTag();
      int w = wide, h = tall;
      if (box instanceof Box) {
        Box at = (Box) box;
        w = px(at.x + at.w) - px(at.x);
        h = px(at.y + at.h) - px(at.y);
      }
      one.measure(MeasureSpec.makeMeasureSpec(w, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(h, MeasureSpec.EXACTLY));
    }
    setMeasuredDimension(wide, tall);
  }

  @Override
  protected void onLayout(boolean changed, int left, int top, int right, int bottom) {
    for (int i = 0; i < getChildCount(); i++) {
      View one = getChildAt(i);
      Object box = one.getTag();
      int x = 0, y = 0;
      if (box instanceof Box) {
        x = px(((Box) box).x);
        y = px(((Box) box).y);
      }
      one.layout(x, y, x + one.getMeasuredWidth(), y + one.getMeasuredHeight());
    }
  }

  @Override
  public boolean shouldDelayChildPressedState() {
    return false;
  }
}

/** The whole window: the page, and what lies over it, inside what the phone keeps free. */
final class Whole extends Holder {
  Insets free = Insets.NONE;
  final Holder under;

  Whole(Context context, Box of, Holder under) {
    super(context, of);
    this.under = under;
    addView(under);
  }

  @Override
  protected void onMeasure(int across, int down) {
    super.onMeasure(across, down);
    int wide = getMeasuredWidth() - free.left - free.right, tall = getMeasuredHeight() - free.top - free.bottom;
    under.measure(MeasureSpec.makeMeasureSpec(Math.max(wide, 0), MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(Math.max(tall, 0), MeasureSpec.EXACTLY));
  }

  @Override
  protected void onLayout(boolean changed, int left, int top, int right, int bottom) {
    super.onLayout(changed, left, top, right, bottom);
    for (int i = 0; i < getChildCount(); i++) {
      View one = getChildAt(i);
      if (one == under || one.getTag() instanceof Box) {
        one.offsetLeftAndRight(free.left);
        one.offsetTopAndBottom(free.top);
      }
    }
  }

  @Override
  protected void onSizeChanged(int wide, int tall, int before, int high) {
    /* Not at once: Android drops what asks for a new layout while it lays out. */
    post(this::tells);
  }

  void tells() {
    double d = Calls.density;
    if (getWidth() == 0) return;
    Program.roomed((int) (getWidth() / d), (int) (getHeight() / d), (int) Math.ceil(free.left / d), (int) Math.ceil(free.top / d), (int) Math.ceil(free.right / d), (int) Math.ceil(free.bottom / d));
  }
}

/** A page, a sheet or anything else that scrolls, with its bar on top. */
final class Scroller extends FrameLayout {
  final Box of;
  final NestedScrollView down;
  final HorizontalScrollView across;
  int wanted = -1, wide = -1;

  /** `ways` is 0 for down, 1 for across and 2 for both. */
  Scroller(Context context, Box of, int ways) {
    super(context);
    this.of = of;
    Runnable tells = this::tells;
    down = ways == 1 ? null : new NestedScrollView(context);
    across = ways == 0 ? null : new HorizontalScrollView(context);
    ViewGroup last = down != null ? down : across;
    addView(last, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
    if (ways == 2) {
      down.addView(across, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT));
      last = across;
    }
    last.addView(of.inner, new LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT));
    if (down != null) down.setOnScrollChangeListener((NestedScrollView.OnScrollChangeListener) (v, x, y, a, b) -> tells.run());
    if (across != null) across.setOnScrollChangeListener((v, x, y, a, b) -> tells.run());
  }

  private void tells() {
    if (!of.sets) Program.scrolled(of.id, across == null ? 0 : (int) (across.getScrollX() / Calls.density), down == null ? 0 : (int) (down.getScrollY() / Calls.density));
  }

  @Override
  protected void onLayout(boolean changed, int left, int top, int right, int bottom) {
    of.sets = true;
    super.onLayout(changed, left, top, right, bottom);
    if (wanted >= 0 && down != null) down.scrollTo(0, Holder.px(wanted));
    if (wide >= 0 && across != null) across.scrollTo(Holder.px(wide), 0);
    wanted = wide = -1;
    of.sets = false;
  }
}

/** A drawing: a row of numbers, where each step begins with its letter. */
final class Sketch extends View {
  final Box of;
  double[] at = {}, spots = {};
  String[] words = {}, labels = {};
  private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
  private final Path path = new Path();
  private final Parts parts = new Parts();

  Sketch(Context context, Box of) {
    super(context);
    this.of = of;
    ViewCompat.setAccessibilityDelegate(this, parts);
  }

  void shows() {
    parts.invalidateRoot();
    invalidate();
  }

  private void colors(double from, double end, double slant, RectF over) {
    int first = (int) (long) from, last = (int) (long) end;
    paint.setShader(null);
    paint.setColor(first);
    if (first == last) return;
    double turn = Math.toRadians(slant - 90), x = over.centerX(), y = over.centerY();
    double reach = (Math.abs(over.width() * Math.cos(turn)) + Math.abs(over.height() * Math.sin(turn))) / 2;
    float dx = (float) (Math.cos(turn) * reach), dy = (float) (Math.sin(turn) * reach);
    paint.setColor(0xff000000);
    paint.setShader(new LinearGradient((float) x - dx, (float) y - dy, (float) x + dx, (float) y + dy, first, last, Shader.TileMode.CLAMP));
  }

  @Override
  protected void onDraw(Canvas to) {
    double from = 0, end = 0, slant = 0;
    RectF box = new RectF();
    to.save();
    to.translate(getPaddingLeft(), getPaddingTop());
    to.scale(Calls.density, Calls.density);
    for (int i = 0; i < at.length; ) {
      char step = (char) at[i++];
      switch (step) {
        case '(':
          to.save();
          to.translate((float) (at[i] + at[i + 2]), (float) (at[i + 1] + at[i + 3]));
          to.rotate((float) at[i + 4]);
          to.scale((float) at[i + 5], (float) at[i + 5]);
          to.translate((float) -at[i], (float) -at[i + 1]);
          i += 6;
          break;
        case ')':
          to.restore();
          break;
        case 'p':
          path.rewind();
          break;
        case 'm':
          path.moveTo((float) at[i], (float) at[i + 1]);
          i += 2;
          break;
        case 'l':
          path.lineTo((float) at[i], (float) at[i + 1]);
          i += 2;
          break;
        case 'c':
          path.cubicTo((float) at[i], (float) at[i + 1], (float) at[i + 2], (float) at[i + 3], (float) at[i + 4], (float) at[i + 5]);
          i += 6;
          break;
        case 'z':
          path.close();
          break;
        case 'o':
        case 'r':
          box.set((float) at[i], (float) at[i + 1], (float) (at[i] + at[i + 2]), (float) (at[i + 1] + at[i + 3]));
          if (step == 'o') {
            path.addOval(box, Path.Direction.CW);
            i += 4;
          } else {
            path.addRoundRect(box, (float) at[i + 4], (float) at[i + 4], Path.Direction.CW);
            i += 5;
          }
          break;
        case 'f':
          from = at[i];
          end = at[i + 1];
          slant = at[i + 2];
          i += 3;
          break;
        case 'g':
        case 's':
          path.computeBounds(box, true);
          colors(from, end, slant, box);
          paint.setStyle(step == 'g' ? Paint.Style.FILL : Paint.Style.STROKE);
          if (step == 's') {
            paint.setStrokeWidth((float) at[i++]);
            paint.setStrokeCap(Paint.Cap.ROUND);
            paint.setStrokeJoin(Paint.Join.ROUND);
          }
          to.drawPath(path, paint);
          break;
        case 't':
          String said = words[(int) at[i]];
          int anchor = (int) at[i + 3];
          float x = (float) at[i + 1], y = (float) at[i + 2], size = (float) at[i + 4];
          paint.setStyle(Paint.Style.FILL);
          paint.setTextSize(size);
          paint.setTypeface(Calls.face((int) at[i + 5]));
          paint.setTextAlign(anchor == 1 ? Paint.Align.CENTER : anchor == 2 ? Paint.Align.RIGHT : Paint.Align.LEFT);
          box.set(x, y - size, x + paint.measureText(said), y);
          colors(from, end, slant, box);
          to.drawText(said, x, y, paint);
          i += 6;
          break;
        default:
          i += 5;
      }
    }
    to.restore();
  }

  private double in(float place, int pad) {
    return (place - pad) / Calls.density;
  }

  @Override
  public boolean onTouchEvent(MotionEvent event) {
    double x = in(event.getX(), getPaddingLeft()), y = in(event.getY(), getPaddingTop());
    int what = event.getActionMasked();
    if (what == MotionEvent.ACTION_DOWN || what == MotionEvent.ACTION_MOVE) Program.pointed(true, x, y);
    else if (what == MotionEvent.ACTION_UP) Program.touched(of.id, x, y);
    if (what == MotionEvent.ACTION_UP || what == MotionEvent.ACTION_CANCEL) Program.pointed(false, 0, 0);
    return true;
  }

  @Override
  public boolean dispatchHoverEvent(MotionEvent event) {
    return parts.dispatchHoverEvent(event) || super.dispatchHoverEvent(event);
  }

  /** The parts that have a name, for the screen reader. */
  private final class Parts extends ExploreByTouchHelper {
    Parts() {
      super(Sketch.this);
    }

    @Override
    protected int getVirtualViewAt(float x, float y) {
      double across = in(x, getPaddingLeft()), down = in(y, getPaddingTop());
      for (int i = labels.length - 1; i >= 0; i--)
        if (across >= spots[i * 5] && down >= spots[i * 5 + 1] && across < spots[i * 5 + 2] && down < spots[i * 5 + 3]) return i;
      return HOST_ID;
    }

    @Override
    protected void getVisibleVirtualViews(List<Integer> all) {
      for (int i = 0; i < labels.length; i++) all.add(i);
    }

    @Override
    protected void onPopulateNodeForVirtualView(int which, AccessibilityNodeInfoCompat node) {
      boolean there = which < labels.length;
      node.setText(there ? labels[which] : "");
      Rect place = new Rect(0, 0, 1, 1);
      if (there) {
        place.set(Holder.px(spots[which * 5]), Holder.px(spots[which * 5 + 1]), Holder.px(spots[which * 5 + 2]), Holder.px(spots[which * 5 + 3]));
        place.offset(getPaddingLeft(), getPaddingTop());
        if (spots[which * 5 + 4] != 0) {
          node.setClassName("android.widget.Button");
          node.addAction(AccessibilityNodeInfoCompat.ACTION_CLICK);
        }
      }
      if (place.isEmpty()) place.set(place.left, place.top, place.left + 1, place.top + 1);
      node.setBoundsInParent(place);
    }

    @Override
    protected boolean onPerformActionForVirtualView(int which, int action, Bundle more) {
      if (action != AccessibilityNodeInfoCompat.ACTION_CLICK || which >= labels.length) return false;
      Program.touched(of.id, (spots[which * 5] + spots[which * 5 + 2]) / 2, (spots[which * 5 + 1] + spots[which * 5 + 3]) / 2);
      return true;
    }
  }
}

/** What C asks for, all of it on the phone's own thread but the network. */
final class Calls {
  static Main main;
  /** What gives views their colors and forms: the phone's theme, light or dark. */
  static Context context;
  static float density = 1;
  private static int[] theme;
  private static boolean own, runs, wants, seen;
  private static Snackbar notice;
  private static long before;

  static String text(byte[] words) {
    return words == null ? "" : new String(words, StandardCharsets.UTF_8);
  }

  static byte[] bytes(CharSequence words) {
    return words.toString().getBytes(StandardCharsets.UTF_8);
  }

  static Typeface face(int weight) {
    return weight == 0 ? Typeface.DEFAULT : Typeface.create(Typeface.DEFAULT, weight, false);
  }

  private static TextView letters() {
    TextView made = new TextView(context);
    made.setTextSize(16);
    made.setTextColor(color(com.google.android.material.R.attr.colorOnSurface));
    return made;
  }

  static int color(int name) {
    return MaterialColors.getColor(context, name, 0);
  }

  // ---- Views ----

  static Box make(int id, int kind) {
    if (kind == Kind.ROOT) return id == 0 ? main.under : main.over;
    Box box = new Box(id, kind);
    switch (kind) {
      case Kind.WORDS:
      case Kind.PROSE:
        box.words = letters();
        box.view = box.words;
        break;
      case Kind.READOUT:
        box.label = letters();
        box.words = letters();
        box.label.setTextSize(14);
        box.label.setTextColor(color(com.google.android.material.R.attr.colorOnSurfaceVariant));
        box.words.setTextSize(24);
        box.view = column(box.label, box.words);
        break;
      case Kind.BUTTON:
      case Kind.MENU:
        button(box);
        break;
      case Kind.TILE:
        box.inner = new Holder(context, box);
        box.inner.setClickable(true);
        box.inner.setFocusable(true);
        box.inner.setOnClickListener(v -> Program.pressed(id));
        TypedValue ripple = new TypedValue();
        context.getTheme().resolveAttribute(android.R.attr.selectableItemBackground, ripple, true);
        box.inner.setForeground(context.getDrawable(ripple.resourceId));
        box.inner.setClipToOutline(true);
        box.view = box.inner;
        break;
      case Kind.TOGGLE:
        MaterialSwitch flips = new MaterialSwitch(context);
        flips.setOnClickListener(v -> Program.pressed(id));
        flips.setTextSize(16);
        flips.setSwitchPadding(Holder.px(12));
        box.words = flips;
        box.view = box.value = flips;
        break;
      case Kind.FIELD:
        field(box);
        break;
      case Kind.TABS:
        box.view = new FrameLayout(context);
        break;
      case Kind.CHOICE:
        choice(box);
        break;
      case Kind.DAY:
        day(box);
        break;
      case Kind.SLIDER:
        Slider slides = new Slider(context);
        slides.addOnChangeListener((s, value, person) -> {
          if (person && !box.sets) Program.slid(id, box.least + value * (box.most - box.least));
        });
        slides.setLabelFormatter(value -> {
          double now = box.least + value * (box.most - box.least);
          return box.most - box.least >= 10 ? String.valueOf(Math.round(now)) : String.format("%.2f", now);
        });
        box.label = letters();
        box.value = slides;
        box.view = column(box.label, slides);
        break;
      case Kind.PROGRESS:
        box.label = letters();
        box.value = new LinearProgressIndicator(context);
        ((LinearProgressIndicator) box.value).setMax(1000);
        box.view = column(box.label, box.value);
        ((LinearLayout.LayoutParams) box.value.getLayoutParams()).topMargin = Holder.px(8);
        break;
      case Kind.PICTURE:
        ImageView picture = new ImageView(context);
        picture.setScaleType(ImageView.ScaleType.CENTER_CROP);
        picture.setClipToOutline(true);
        picture.setCropToPadding(true);
        box.view = picture;
        break;
      case Kind.DRAWING:
        box.view = new Sketch(context, box);
        break;
      case Kind.PAGE:
      case Kind.SHEET:
      case Kind.SCROLL:
      case Kind.FEED:
      case Kind.POPUP:
        scrolls(box, 0);
        break;
      default:
        box.inner = new Holder(context, box);
        box.view = box.inner;
    }
    ready(box);
    return box;
  }

  private static void ready(Box box) {
    box.view.setTag(box);
    box.plain = box.view.getBackground();
    box.pads = new int[] {box.view.getPaddingLeft(), box.view.getPaddingTop(), box.view.getPaddingRight(), box.view.getPaddingBottom()};
    if (box.kind == Kind.TILE || box.kind == Kind.BUTTON || box.kind == Kind.MENU)
      box.view.setOnTouchListener((v, event) -> {
        int what = event.getActionMasked();
        if (what == MotionEvent.ACTION_DOWN) Program.held(box.id, true);
        else if (what == MotionEvent.ACTION_UP || what == MotionEvent.ACTION_CANCEL) Program.held(box.id, false);
        return false;
      });
  }

  /** Puts a new view where the old one stood. */
  private static void replace(Box box, View old) {
    ready(box);
    box.view.setTooltipText(box.hint);
    if (!(old.getParent() instanceof ViewGroup)) return;
    ViewGroup up = (ViewGroup) old.getParent();
    int at = up.indexOfChild(old);
    up.removeViewAt(at);
    up.addView(box.view, at);
  }

  private static LinearLayout column(View first, View second) {
    LinearLayout made = new LinearLayout(context);
    made.setOrientation(LinearLayout.VERTICAL);
    for (View one : new View[] {first, second}) made.addView(one, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));
    return made;
  }

  private static void button(Box box) {
    int[] styles = {com.google.android.material.R.attr.materialButtonTonalStyle, com.google.android.material.R.attr.materialButtonStyle, com.google.android.material.R.attr.borderlessButtonStyle, com.google.android.material.R.attr.materialButtonStyle};
    MaterialButton made = new MaterialButton(context, null, box.kind == Kind.MENU ? com.google.android.material.R.attr.materialButtonOutlinedStyle : styles[box.tone]);
    /* As wide as a finger, where the look asks for 88 points: four fit side by side. */
    made.setMinWidth(0);
    made.setMinimumWidth(Holder.px(48));
    if (box.words != null) made.setText(box.words.getText());
    made.setOnClickListener(v -> Program.pressed(box.id));
    box.words = made;
    box.view = made;
  }

  private static void field(Box box) {
    TextInputLayout around = new TextInputLayout(context);
    TextInputEditText entry = new TextInputEditText(around.getContext());
    around.addView(entry);
    entry.addTextChangedListener(new TextWatcher() {
      @Override
      public void beforeTextChanged(CharSequence words, int a, int b, int c) {}

      @Override
      public void onTextChanged(CharSequence words, int a, int b, int c) {}

      @Override
      public void afterTextChanged(Editable words) {
        if (!box.sets) Program.typed(box.id, bytes(words));
      }
    });
    entry.setOnEditorActionListener((v, action, key) -> {
      if (box.lines > 1) return false;
      if (key != null && key.getAction() != KeyEvent.ACTION_DOWN) return true;
      Program.entered(box.id);
      return box.enters;
    });
    entry.setOnFocusChangeListener((v, on) -> Program.focused(box.id, on));
    box.value = entry;
    box.words = entry;
    box.view = around;
  }

  // @spec PICK-002
  private static void choice(Box box) {
    TextInputLayout around = new TextInputLayout(context, null, com.google.android.material.R.attr.textInputOutlinedExposedDropdownMenuStyle);
    MaterialAutoCompleteTextView list = new MaterialAutoCompleteTextView(around.getContext(), null);
    list.setInputType(InputType.TYPE_NULL);
    around.addView(list, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));
    list.setOnItemClickListener((all, row, at, unused) -> Program.chose(box.id, bytes(box.offers.get(at))));
    box.value = list;
    box.words = list;
    box.view = around;
  }

  // @spec PICK-002
  private static void day(Box box) {
    TextInputLayout around = new TextInputLayout(context);
    TextInputEditText shows = new TextInputEditText(around.getContext());
    shows.setInputType(InputType.TYPE_NULL);
    shows.setFocusable(false);
    around.addView(shows);
    shows.setOnClickListener(v -> {
      MaterialDatePicker.Builder<Long> asks = MaterialDatePicker.Builder.datePicker().setTitleText(around.getHint());
      if (!box.day.isEmpty()) asks.setSelection(LocalDate.parse(box.day).atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli());
      MaterialDatePicker<Long> calendar = asks.build();
      calendar.addOnPositiveButtonClickListener(at -> Program.chose(box.id, bytes(Instant.ofEpochMilli(at).atZone(ZoneOffset.UTC).toLocalDate().toString())));
      if (main.getSupportFragmentManager().findFragmentByTag("day") == null) calendar.show(main.getSupportFragmentManager(), "day");
    });
    box.value = shows;
    box.words = shows;
    box.view = around;
  }

  private static final int[][] ON = {{android.R.attr.state_checked}, {}};

  /** The bar holds five at most. More of them stand in a row that moves. */
  private static void tabs(Box box, int on) {
    FrameLayout holds = (FrameLayout) box.view;
    boolean few = box.offers.size() <= 5;
    if (box.anew) {
      box.anew = false;
      holds.removeAllViews();
      if (few) {
        BottomNavigationView bar = new BottomNavigationView(context);
        bar.setLabelVisibilityMode(BottomNavigationView.LABEL_VISIBILITY_LABELED);
        bar.setItemIconTintList(null);
        if (box.pictures.isEmpty()) {
          // The mark around a picture would be around nothing, so the words show which is on.
          bar.setItemActiveIndicatorEnabled(false);
          bar.setItemTextColor(new ColorStateList(ON, new int[] {color(androidx.appcompat.R.attr.colorPrimary), color(com.google.android.material.R.attr.colorOnSurfaceVariant)}));
        }
        for (int i = 0; i < box.offers.size(); i++) {
          MenuItem one = bar.getMenu().add(0, i + 1, i, box.offers.get(i));
          if (box.pictures.get(i) != null) one.setIcon(new BitmapDrawable(context.getResources(), box.pictures.get(i)));
        }
        bar.setOnItemSelectedListener(one -> {
          if (!box.sets) Program.linked(box.id, one.getItemId() - 1);
          return box.sets;
        });
        holds.addView(bar);
      } else {
        TabLayout row = new TabLayout(context);
        row.setTabMode(TabLayout.MODE_SCROLLABLE);
        for (int i = 0; i < box.offers.size(); i++) {
          TabLayout.Tab one = row.newTab().setText(box.offers.get(i));
          if (box.pictures.get(i) != null) one.setIcon(new BitmapDrawable(context.getResources(), box.pictures.get(i)));
          row.addTab(one, false);
        }
        row.setTabIconTint(null);
        row.addOnTabSelectedListener(new TabLayout.OnTabSelectedListener() {
          @Override
          public void onTabSelected(TabLayout.Tab one) {
            if (!box.sets) Program.linked(box.id, one.getPosition());
          }

          @Override
          public void onTabUnselected(TabLayout.Tab one) {}

          @Override
          public void onTabReselected(TabLayout.Tab one) {}
        });
        holds.addView(row);
      }
      if (own) themed(box);
    }
    if (on < 0) return;
    if (few) ((BottomNavigationView) holds.getChildAt(0)).setSelectedItemId(on + 1);
    else ((TabLayout) holds.getChildAt(0)).selectTab(((TabLayout) holds.getChildAt(0)).getTabAt(on));
  }

  private static void scrolls(Box box, int ways) {
    box.inner = new Holder(context, box);
    box.scroller = new Scroller(context, box, ways);
    box.view = box.scroller;
    if (box.kind != Kind.PAGE && box.kind != Kind.SHEET && box.kind != Kind.POPUP) return;
    LinearLayout whole = new LinearLayout(context);
    whole.setOrientation(LinearLayout.VERTICAL);
    if (box.kind != Kind.POPUP) {
      box.bar = new MaterialToolbar(context);
      box.bar.setBackgroundColor(0);
      box.bar.setNavigationOnClickListener(v -> Program.back());
      box.bar.setVisibility(View.GONE);
      whole.addView(box.bar, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, Holder.px(BAR)));
    }
    whole.addView(box.scroller, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1));
    whole.setClipToOutline(true);
    box.view = whole;
    if (box.kind == Kind.PAGE) return;
    // What lies over the page takes presses itself, and those beside it lead back.
    whole.setClickable(true);
    box.scrim = new View(context);
    if (box.kind == Kind.SHEET) box.scrim.setBackgroundColor(0x66000000);
    box.scrim.setOnClickListener(v -> Program.back());
    box.scrim.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
  }

  /** How high the bar of a page is. */
  private static final int BAR = 64;

  static void gone(Box box) {
    out(box.view);
    if (box.scrim != null) out(box.scrim);
    if (box.inner != null) box.inner.removeAllViews();
  }

  private static void out(View view) {
    if (view.getParent() instanceof ViewGroup) ((ViewGroup) view.getParent()).removeView(view);
  }

  // ---- What they hold ----

  static void words(Box box, char what, byte[] given) {
    String words = text(given);
    box.sets = true;
    if (what == 'h') {
      box.hint = given == null ? null : words;
      box.view.setTooltipText(box.hint);
    } else if (what == 'c') {
      box.anew = true;
      if (given != null) box.offers.add(words);
      else {
        box.offers.clear();
        box.pictures.clear();
      }
    } else if (what == 'd') {
      box.day = words;
      box.words.setText(words.isEmpty() ? "" : LocalDate.parse(words).format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM)));
    } else if (what == 't') {
      TextInputEditText entry = (TextInputEditText) box.value;
      int at = entry.getSelectionEnd();
      boolean end = at >= entry.length();
      entry.setText(words);
      if (entry.hasFocus()) entry.setSelection(end ? entry.length() : Math.min(Math.max(at, 0), entry.length()));
    } else if (box.bar != null && what == 'w') {
      box.bar.setTitle(words);
      bars(box);
    } else if (what == 'w') {
      box.said = null;
      box.words.setText(words);
    } else if (Kind.framed(box.kind)) ((TextInputLayout) box.view).setHint(words);
    else if (box.label != null) {
      box.label.setText(words);
      if (box.value != null) box.value.setContentDescription(words);
    } else if (box.kind == Kind.BUTTON || box.kind == Kind.MENU || box.kind == Kind.TOGGLE) box.words.setText(words);
    else box.view.setContentDescription(words);
    box.sets = false;
  }

  private static void bars(Box box) {
    boolean there = box.bar.getNavigationIcon() != null || box.bar.getTitle() != null && box.bar.getTitle().length() > 0;
    box.bar.setVisibility(there ? View.VISIBLE : View.GONE);
  }

  /** The keyboard for each kind of field, in the order that the shared part has them. */
  private static final int[] TAKES = {
    InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES,
    InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
    InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL | InputType.TYPE_NUMBER_FLAG_SIGNED,
    InputType.TYPE_CLASS_PHONE,
    InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI,
    InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD
  };

  static void number(Box box, char what, double value) {
    box.sets = true;
    switch (what) {
      case 'k':
        if (box.kind == Kind.BUTTON && box.tone != (int) value) {
          View old = box.view;
          box.tone = (int) value;
          button(box);
          replace(box, old);
        }
        break;
      case 'o':
        if (box.kind == Kind.TOGGLE) ((MaterialSwitch) box.view).setChecked(value > 0);
        else if (box.kind == Kind.TABS) tabs(box, (int) value);
        else if (box.kind == Kind.CHOICE) {
          MaterialAutoCompleteTextView list = (MaterialAutoCompleteTextView) box.value;
          if (box.anew) list.setSimpleItems(box.offers.toArray(new String[0]));
          box.anew = false;
          list.setText(value < 0 ? "" : box.offers.get((int) value), false);
        } else box.view.setSelected(value > 0);
        break;
      case 'i':
        box.takes = TAKES[(int) value];
        break;
      case 'n':
        TextInputEditText entry = (TextInputEditText) box.value;
        int kind = box.takes | (value > 1 ? InputType.TYPE_TEXT_FLAG_MULTI_LINE : 0);
        // Setting the same again would take the cursor to the start of a secret.
        if (box.lines == Math.max((int) value, 1) && entry.getInputType() == kind) break;
        box.lines = Math.max((int) value, 1);
        entry.setSingleLine(box.lines == 1);
        entry.setGravity((box.lines == 1 ? Gravity.CENTER_VERTICAL : Gravity.TOP) | Gravity.START);
        entry.setInputType(kind);
        entry.setMinLines(box.lines);
        break;
      case 'e':
        box.enters = value != 0;
        if (box.lines == 1) ((TextView) box.value).setImeOptions(box.enters ? EditorInfo.IME_ACTION_DONE : EditorInfo.IME_ACTION_NEXT);
        break;
      case 'a':
        box.least = value;
        break;
      case 'z':
        box.most = Math.max(value, box.least + 1e-9);
        break;
      case 'v':
        if (box.kind == Kind.SLIDER) ((Slider) box.value).setValue((float) Math.min(1, Math.max(0, (value - box.least) / (box.most - box.least))));
        else progress((LinearProgressIndicator) box.value, value);
        break;
      case 'b':
        if (value == 0) box.bar.setNavigationIcon(null);
        else if (box.kind == Kind.SHEET) box.bar.setNavigationIcon(context.getDrawable(R.drawable.lidra_close));
        else box.bar.setNavigationIcon(context.getDrawable(R.drawable.lidra_back));
        box.bar.setNavigationContentDescription(box.kind == Kind.SHEET ? "Close" : "Back");
        bars(box);
        break;
      case 'd':
        if (value != 0) {
          View old = box.view;
          scrolls(box, (int) value);
          replace(box, old);
        }
        break;
      case 'x':
        box.scroller.wide = (int) value;
        box.scroller.requestLayout();
        break;
      case 'y':
        box.scroller.wanted = (int) value;
        box.scroller.requestLayout();
        break;
      default:
    }
    box.sets = false;
  }

  private static void progress(LinearProgressIndicator to, double part) {
    if (to.isIndeterminate() != part < 0) {
      to.setVisibility(View.INVISIBLE);
      to.setIndeterminate(part < 0);
      to.setVisibility(View.VISIBLE);
    }
    if (part >= 0) to.setProgressCompat((int) (part * 1000), false);
  }

  static void phrase(Box box, byte[] given, int[] look, double[] sizes, int link) {
    if (box.said == null) box.said = new SpannableStringBuilder();
    int from = box.said.length();
    box.said.append(text(given));
    int end = box.said.length();
    List<Object> spans = new ArrayList<>();
    if (link >= 0) {
      spans.add(new ClickableSpan() {
        @Override
        public void onClick(View v) {
          Program.linked(box.id, link);
        }

        @Override
        public void updateDrawState(TextPaint paint) {
          super.updateDrawState(paint);
          paint.setColor(own ? opaque(theme[3]) : color(androidx.appcompat.R.attr.colorPrimary));
        }
      });
      box.words.setMovementMethod(LinkMovementMethod.getInstance());
    }
    if (look != null) {
      if (look[INK] >= 0) spans.add(new ForegroundColorSpan(opaque(look[INK])));
      if (look[FILL] >= 0) spans.add(new BackgroundColorSpan(opaque(look[FILL])));
      if (look[WEIGHT] > 0) spans.add(new TypefaceSpan(face(look[WEIGHT])));
      if (sizes[LETTER] > 0) spans.add(new AbsoluteSizeSpan((int) TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, (float) sizes[LETTER], context.getResources().getDisplayMetrics())));
    }
    for (Object span : spans) box.said.setSpan(span, from, end, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
    box.words.setText(box.said);
  }

  static void picture(Box box, int[] colors, int wide, int tall) {
    if (box.kind == Kind.TABS) box.pictures.put(box.offers.size() - 1, Bitmap.createBitmap(colors, wide, tall, Bitmap.Config.ARGB_8888));
    else if (wide == 0 || tall == 0) ((ImageView) box.view).setImageDrawable(null);
    else ((ImageView) box.view).setImageBitmap(Bitmap.createBitmap(colors, wide, tall, Bitmap.Config.ARGB_8888));
  }

  static void draw(Box box, double[] at, byte[][] words, byte[][] labels, double[] spots) {
    Sketch to = (Sketch) box.view;
    to.at = at;
    to.spots = spots;
    to.words = new String[words.length];
    for (int i = 0; i < words.length; i++) to.words[i] = text(words[i]);
    to.labels = new String[labels.length];
    for (int i = 0; i < labels.length; i++) to.labels[i] = text(labels[i]);
    to.shows();
  }

  // ---- Looks ----

  private static final int FILL = 0, END = 1, INK = 2, EDGE = 3, LINE = 4, WEIGHT = 5, SHADE = 6, ACROSS = 8, DOWN = 9, OVER = 10;
  private static final int SLANT = 0, CORNER = 1, LETTER = 2, SHOWN = 3, TURN = 4, SCALE = 5;

  static int opaque(int color) {
    return 0xff000000 | color;
  }

  private static ColorStateList one(int color) {
    return ColorStateList.valueOf(opaque(color));
  }

  /** The app's own colors on a control that has no look, where it was given a theme. */
  private static void themed(Box box) {
    int accent = theme[3], danger = theme[4], ink = theme[5], paper = theme[0], sunk = theme[2];
    if (box.kind == Kind.BUTTON || box.kind == Kind.MENU) {
      MaterialButton button = (MaterialButton) box.view;
      int fill = box.tone == 1 ? accent : box.tone == 3 ? danger : sunk;
      if (box.tone != 2 && box.kind == Kind.BUTTON) button.setBackgroundTintList(one(fill));
      button.setTextColor(one(box.tone == 1 || box.tone == 3 ? on(fill) : box.kind == Kind.MENU || box.tone == 2 ? accent : ink));
    } else if (box.kind == Kind.TOGGLE) {
      MaterialSwitch flips = (MaterialSwitch) box.view;
      flips.setTrackTintList(new ColorStateList(ON, new int[] {opaque(accent), opaque(sunk)}));
      flips.setThumbTintList(new ColorStateList(ON, new int[] {opaque(on(accent)), opaque(theme[6])}));
    } else if (box.kind == Kind.TABS && ((FrameLayout) box.view).getChildAt(0) instanceof BottomNavigationView) {
      BottomNavigationView bar = (BottomNavigationView) ((FrameLayout) box.view).getChildAt(0);
      bar.setBackgroundColor(opaque(theme[1]));
      bar.setItemTextColor(new ColorStateList(ON, new int[] {opaque(box.pictures.isEmpty() ? accent : ink), opaque(theme[6])}));
      bar.setItemActiveIndicatorColor(one(sunk));
    } else if (box.kind == Kind.TABS && ((FrameLayout) box.view).getChildAt(0) instanceof TabLayout) {
      TabLayout row = (TabLayout) ((FrameLayout) box.view).getChildAt(0);
      row.setBackgroundColor(opaque(theme[1]));
      row.setTabTextColors(opaque(theme[6]), opaque(ink));
      row.setSelectedTabIndicatorColor(opaque(accent));
    } else if (Kind.framed(box.kind)) {
      TextInputLayout field = (TextInputLayout) box.view;
      field.setBoxStrokeColor(opaque(accent));
      field.setHintTextColor(one(accent));
      field.setDefaultHintTextColor(one(theme[6]));
    } else if (box.kind == Kind.SLIDER) {
      Slider slides = (Slider) box.value;
      slides.setThumbTintList(one(accent));
      slides.setTrackActiveTintList(one(accent));
      slides.setTrackInactiveTintList(one(sunk));
    } else if (box.kind == Kind.PROGRESS) {
      ((LinearProgressIndicator) box.value).setIndicatorColor(opaque(accent));
      ((LinearProgressIndicator) box.value).setTrackColor(opaque(sunk));
    } else if (box.bar != null) {
      box.bar.setTitleTextColor(opaque(ink));
      box.bar.setNavigationIconTint(opaque(ink));
    }
    if (box.words != null && box.kind != Kind.BUTTON && box.kind != Kind.MENU) box.words.setTextColor(opaque(ink));
    if (box.label != null) box.label.setTextColor(opaque(theme[6]));
  }

  /** The theme's paper or ink, whichever can be read on this color. */
  private static int on(int color) {
    boolean light = MaterialColors.isColorLight(opaque(color)), paperLight = MaterialColors.isColorLight(opaque(theme[0]));
    return light == paperLight ? theme[5] : theme[0];
  }

  // @spec NATIVE-010, NATIVE-011, NATIVE-012
  static void wear(Box box, int[] look, double[] sizes, double[] steps) {
    if (box == main.under) {
      main.fills(look[FILL] >= 0 ? look[FILL] : theme[0], look[FILL] >= 0 ? look[END] : theme[0], (float) sizes[SLANT]);
      return;
    }
    View view = box.view;
    if (box.kind == Kind.BUTTON && box.worn) {
      // A look that goes leaves nothing behind.
      button(box);
      replace(box, view);
      view = box.view;
    }
    if (own) themed(box);
    else if (box.kind == Kind.BUTTON && box.tone == 3) {
      ((MaterialButton) view).setBackgroundTintList(ColorStateList.valueOf(color(androidx.appcompat.R.attr.colorError)));
      ((MaterialButton) view).setTextColor(color(com.google.android.material.R.attr.colorOnError));
    }
    box.over = look[OVER];
    if (steps != null) box.steps = at -> {
      double place = at * 40;
      int first = Math.min((int) place, 39);
      return (float) (steps[first] + (steps[first + 1] - steps[first]) * (place - first));
    };
    letters(box, look, sizes);
    if (box.kind == Kind.BUTTON || box.kind == Kind.MENU) box.worn |= wearButton((MaterialButton) view, look, sizes);
    else if (Kind.framed(box.kind)) {
      TextInputLayout field = (TextInputLayout) view;
      if (look[FILL] >= 0) field.setBoxBackgroundColor(opaque(look[FILL]));
      if (look[EDGE] >= 0) field.setBoxStrokeColor(opaque(look[EDGE]));
      float corner = Holder.px(sizes[CORNER]);
      if (corner > 0) field.setBoxCornerRadii(corner, corner, corner, corner);
    } else behind(box, look, sizes);
    float turn = (float) sizes[TURN], scale = (float) sizes[SCALE], shown = (float) sizes[SHOWN];
    if (box.over > 0 && box.put) {
      view.animate().alpha(shown).rotation(turn).scaleX(scale).scaleY(scale).setDuration(box.over).setInterpolator(box.steps);
      return;
    }
    view.setAlpha(shown);
    view.setRotation(turn);
    view.setScaleX(scale);
    view.setScaleY(scale);
  }

  private static void letters(Box box, int[] look, double[] sizes) {
    if (box.words == null) return;
    if (look[INK] >= 0) {
      box.words.setTextColor(opaque(look[INK]));
      if (box.label != null) box.label.setTextColor(opaque(look[INK]));
    } else if (!own && box.kind != Kind.BUTTON && box.kind != Kind.MENU) box.words.setTextColor(color(com.google.android.material.R.attr.colorOnSurface));
    boolean control = box.kind == Kind.BUTTON || box.kind == Kind.MENU;
    if (sizes[LETTER] > 0) box.words.setTextSize((float) sizes[LETTER]);
    else if (!control) box.words.setTextSize(box.kind == Kind.READOUT ? 24 : 16);
    if (look[WEIGHT] > 0 || !control) box.words.setTypeface(face(look[WEIGHT]));
  }

  private static boolean wearButton(MaterialButton button, int[] look, double[] sizes) {
    if (look[FILL] >= 0) button.setBackgroundTintList(one(look[FILL]));
    if (look[EDGE] >= 0) {
      button.setStrokeColor(one(look[EDGE]));
      button.setStrokeWidth(Holder.px(look[LINE]));
    }
    if (sizes[CORNER] > 0) button.setCornerRadius(Holder.px(sizes[CORNER]));
    if (look[SHADE] > 0) button.setElevation(Holder.px(look[SHADE] == 2 ? 6 : 2));
    boolean room = look[ACROSS] > 0 || look[DOWN] > 0;
    if (room) {
      button.setPadding(Holder.px(look[ACROSS]), Holder.px(look[DOWN]), Holder.px(look[ACROSS]), Holder.px(look[DOWN]));
      button.setMinWidth(0);
      button.setMinimumWidth(0);
    }
    // A button that the app shapes itself fills the whole of its place.
    if (room || look[FILL] >= 0 || look[EDGE] >= 0) {
      button.setInsetTop(0);
      button.setInsetBottom(0);
    }
    return room || look[FILL] >= 0 || look[EDGE] >= 0 || look[INK] >= 0 || look[WEIGHT] > 0 || look[SHADE] > 0 || sizes[CORNER] > 0 || sizes[LETTER] > 0;
  }

  /** What stands behind a view: its fill, edge, corner and shade. */
  private static void behind(Box box, int[] look, double[] sizes) {
    View view = box.view;
    if (look[FILL] < 0 && look[EDGE] < 0 && look[SHADE] == 0 && sizes[CORNER] == 0) view.setBackground(box.plain);
    else {
      GradientDrawable made = new GradientDrawable();
      if (look[FILL] >= 0) paints(made, look[FILL], look[END], (float) sizes[SLANT]);
      if (look[EDGE] >= 0) made.setStroke(Math.max(Holder.px(look[LINE]), 1), opaque(look[EDGE]));
      made.setCornerRadius(Holder.px(sizes[CORNER]));
      view.setBackground(made);
    }
    view.setElevation(look[FILL] < 0 ? 0 : Holder.px(look[SHADE] == 2 ? 8 : look[SHADE] == 1 ? 2 : 0));
    // What holds others was placed with its room already counted.
    if (box.inner != null) return;
    int across = Holder.px(look[ACROSS]), down = Holder.px(look[DOWN]);
    view.setPadding(box.pads[0] + across, box.pads[1] + down, box.pads[2] + across, box.pads[3] + down);
  }

  /** The colors from one end to the other, at the slant that a page has. */
  static void paints(GradientDrawable to, int from, int end, float slant) {
    if (from == end) {
      to.setColor(opaque(from));
      return;
    }
    GradientDrawable.Orientation[] ways = {
      GradientDrawable.Orientation.BOTTOM_TOP, GradientDrawable.Orientation.BL_TR, GradientDrawable.Orientation.LEFT_RIGHT, GradientDrawable.Orientation.TL_BR,
      GradientDrawable.Orientation.TOP_BOTTOM, GradientDrawable.Orientation.TR_BL, GradientDrawable.Orientation.RIGHT_LEFT, GradientDrawable.Orientation.BR_TL
    };
    to.setOrientation(ways[Math.floorMod(Math.round(slant / 45), 8)]);
    to.setColors(new int[] {opaque(from), opaque(end)});
  }

  // ---- Places ----

  static void order(Box up, Box[] in) {
    ViewGroup to = up == main.over ? main.whole : up.inner;
    if (to == null) return;
    List<View> all = new ArrayList<>();
    if (up == main.over) all.add(main.whole.under);
    for (Box one : in) {
      if (one.scrim != null) all.add(one.scrim);
      all.add(one.view);
    }
    for (int i = to.getChildCount() - 1; i >= 0; i--)
      if (!all.contains(to.getChildAt(i))) to.removeViewAt(i);
    for (int i = 0; i < all.size(); i++) {
      View one = all.get(i);
      if (i < to.getChildCount() && to.getChildAt(i) == one) continue;
      out(one);
      to.addView(one, i);
    }
  }

  static int room(Box box, char what, int given) {
    if (what == 'b') return BAR;
    int none = View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED);
    box.view.forceLayout();
    if (what == 't') {
      box.view.measure(View.MeasureSpec.makeMeasureSpec(Holder.px(given), View.MeasureSpec.EXACTLY), none);
      return (int) Math.ceil(box.view.getMeasuredHeight() / density);
    }
    if (what == 'n' && (box.kind == Kind.WORDS || box.kind == Kind.PROSE || box.kind == Kind.READOUT)) {
      float most = 0;
      for (String word : box.words.getText().toString().split("\\s+")) most = Math.max(most, Layout.getDesiredWidth(word, box.words.getPaint()));
      return (int) Math.ceil((most + box.view.getPaddingLeft() + box.view.getPaddingRight()) / density);
    }
    box.view.measure(none, none);
    // One more, since a text that is a hair too wide would go on a second line.
    return (int) Math.ceil(box.view.getMeasuredWidth() / density) + 1;
  }

  // @spec NATIVE-005, NATIVE-014
  static void place(Box box, int x, int y, int w, int h, int wide, int tall) {
    float before = Holder.px(box.x) + box.view.getTranslationX(), above = Holder.px(box.y) + box.view.getTranslationY();
    box.x = x;
    box.y = y;
    box.w = w;
    box.h = h;
    box.wide = wide;
    box.tall = tall;
    if (box.put && box.over > 0) {
      box.view.setTranslationX(before - Holder.px(x));
      box.view.setTranslationY(above - Holder.px(y));
      box.view.animate().translationX(0).translationY(0).setDuration(box.over).setInterpolator(box.steps);
    }
    box.put = true;
    if (box.inner != null) box.inner.requestLayout();
    box.view.requestLayout();
  }

  // ---- The whole ----

  static void say(byte[] words) {
    if (notice != null) notice.dismiss();
    notice = null;
    if (words == null) return;
    notice = Snackbar.make(context, main.whole, text(words), Snackbar.LENGTH_INDEFINITE);
    notice.show();
  }

  /** While it holds a secret, the screen is in no picture that the phone takes of the app. */
  // @spec PHONE-033
  static void hides(boolean on) {
    if (on) main.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
    else main.getWindow().clearFlags(WindowManager.LayoutParams.FLAG_SECURE);
  }

  static void title(byte[] words) {
    main.setTitle(text(words));
    main.setTaskDescription(new ActivityManager.TaskDescription(text(words)));
  }

  static void theme(int[] colors, boolean isOwn) {
    theme = colors;
    own = isOwn;
  }

  private static final Choreographer.FrameCallback FRAME = new Choreographer.FrameCallback() {
    @Override
    public void doFrame(long now) {
      if (!runs) return;
      if (before != 0) Program.ticked((now - before) / 1e9);
      before = now;
      Choreographer.getInstance().postFrameCallback(this);
    }
  };

  static void frames(boolean on) {
    wants = on;
    runs();
  }

  /** Nothing moves while the app is out of sight. */
  static void seen(boolean now) {
    seen = now;
    runs();
  }

  private static void runs() {
    Choreographer.getInstance().removeFrameCallback(FRAME);
    runs = wants && seen;
    before = 0;
    if (runs) Choreographer.getInstance().postFrameCallback(FRAME);
  }

  static void ended(byte[] words) {
    NestedScrollView around = new NestedScrollView(context);
    TextView said = letters();
    int pad = Holder.px(24);
    said.setPadding(pad, pad, pad, pad);
    said.setText(text(words));
    said.setTextIsSelectable(true);
    around.addView(said);
    around.setFitsSystemWindows(true);
    main.setContentView(around);
  }

  static void leave() {
    main.finishAndRemoveTask();
  }

  // ---- The network ----

  /** What a request has told so far: a number that says of what kind, and its bytes. */
  private static final class Asked {
    final BlockingQueue<Object[]> news = new LinkedBlockingQueue<>(32);
    volatile HttpURLConnection line;
    volatile boolean over;
    byte[] part;

    void tell(int kind, byte[] what) throws InterruptedException {
      Object[] one = {kind, what};
      while (!over && !news.offer(one, 1, TimeUnit.SECONDS)) continue;
    }
  }

  private static final Map<Integer, Asked> ASKED = new ConcurrentHashMap<>();
  private static final AtomicInteger COUNT = new AtomicInteger();

  // @spec PHONE-021
  static int ask(byte[] address, byte[] method, byte[] headers, byte[] body, int unused) {
    int id = COUNT.incrementAndGet();
    Asked it = new Asked();
    ASKED.put(id, it);
    new Thread(() -> {
      try {
        goes(it, text(address), text(method), text(headers), body);
      } catch (Exception why) {
        try {
          it.tell(4, bytes(why(why)));
        } catch (InterruptedException none) {
          Thread.currentThread().interrupt();
        }
      }
    }).start();
    return id;
  }

  private static void goes(Asked it, String address, String method, String headers, byte[] body) throws Exception {
    URL where = new URL(address);
    HttpURLConnection line = (HttpURLConnection) where.openConnection();
    it.line = line;
    line.setInstanceFollowRedirects(false);
    line.setUseCaches(false);
    line.setRequestMethod(method);
    line.setRequestProperty("User-Agent", "Lidra");
    String[] lines = headers.split("\n", -1);
    for (int i = 0; i + 1 < lines.length; i += 2) line.setRequestProperty(lines[i], lines[i + 1]);
    if (body != null) {
      line.setDoOutput(true);
      line.setFixedLengthStreamingMode(body.length);
      try (OutputStream to = line.getOutputStream()) {
        to.write(body);
      }
    }
    int status = line.getResponseCode();
    String leads = line.getHeaderField("Location");
    StringBuilder told = new StringBuilder().append(status);
    if (leads != null) told.append(' ').append(new URL(where, leads));
    told.append('\n');
    for (int i = 0; line.getHeaderField(i) != null; i++) {
      if (line.getHeaderFieldKey(i) == null) continue;
      told.append(line.getHeaderFieldKey(i)).append('\n').append(line.getHeaderField(i)).append('\n');
    }
    it.tell(1, bytes(told));
    try (InputStream from = status >= 400 ? line.getErrorStream() : line.getInputStream()) {
      byte[] some = new byte[16384];
      for (int size; from != null && !it.over && (size = from.read(some)) >= 0; ) {
        ByteArrayOutputStream part = new ByteArrayOutputStream(size);
        part.write(some, 0, size);
        it.tell(2, part.toByteArray());
      }
    }
    it.tell(3, new byte[0]);
  }

  /** Why there is no answer, in the words that a computer has for it. */
  private static String why(Exception met) {
    if (met instanceof java.net.UnknownHostException) return "no machine has that name";
    if (met instanceof java.net.ConnectException) return "nothing answers there";
    if (met instanceof javax.net.ssl.SSLHandshakeException) return "its certificate is not one that this system trusts";
    if (met instanceof javax.net.ssl.SSLException) return "no secure line could be made";
    if (met instanceof java.io.EOFException) return "it closed the line without an answer";
    if (met instanceof java.net.SocketException) return "the line broke";
    String said = String.valueOf(met.getMessage());
    if (said.startsWith("unexpected end of stream")) return "it closed the line without an answer";
    return said.isEmpty() ? "it went wrong" : Character.toLowerCase(said.charAt(0)) + said.substring(1);
  }

  static int news(int id, int wait) throws InterruptedException {
    Asked it = ASKED.get(id);
    Object[] one = it.news.poll(wait, TimeUnit.MILLISECONDS);
    if (one == null) return 0;
    it.part = (byte[]) one[1];
    return (Integer) one[0];
  }

  static byte[] part(int id) {
    return ASKED.get(id).part;
  }

  static void forget(int id) {
    Asked it = ASKED.remove(id);
    it.over = true;
    HttpURLConnection line = it.line;
    if (line != null) new Thread(line::disconnect).start();
  }
}

/** The app's one screen. */
public final class Main extends AppCompatActivity {
  private static boolean started;
  Box under, over;
  Whole whole;
  private boolean night;

  @Override
  public void onCreate(Bundle kept) {
    super.onCreate(null);
    WindowCompat.setDecorFitsSystemWindows(getWindow(), false);
    if (android.os.Build.VERSION.SDK_INT >= 28) getWindow().getAttributes().layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
    Calls.main = this;
    makes();
    getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
      // @spec PHONE-040
      @Override
      public void handleOnBackPressed() {
        if (!Program.back()) moveTaskToBack(true);
      }
    });
    // One that the phone made again, or that was picked from the list of recent apps, has
    // the link of long ago.
    boolean old = kept != null || (getIntent().getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0;
    byte[] address = Calls.bytes(old ? "" : address(getIntent()));
    if (started) {
      Program.anew();
      if (address.length > 0) Program.opened(address);
    } else Program.start(Calls.bytes(getFilesDir().getPath()), Calls.bytes(getCacheDir().getPath()), Calls.bytes(TimeZone.getDefault().getID()), kept != null, address);
    started = true;
  }

  /** What follows the app's own word in a link, as `tasks/3` in `todo:tasks/3`. */
  private static String address(Intent from) {
    Uri link = Intent.ACTION_VIEW.equals(from.getAction()) ? from.getData() : null;
    if (link == null) return "";
    String whole = link.toString();
    whole = whole.substring(whole.indexOf(':') + 1);
    return whole.startsWith("//") ? whole.substring(2) : whole;
  }

  // @spec PHONE-045
  @Override
  protected void onNewIntent(Intent with) {
    super.onNewIntent(with);
    setIntent(with);
    String address = address(with);
    if (!address.isEmpty()) Program.opened(Calls.bytes(address));
  }

  private Context themed(boolean dark) {
    Configuration as = new Configuration(getResources().getConfiguration());
    as.uiMode = as.uiMode & ~Configuration.UI_MODE_NIGHT_MASK | (dark ? Configuration.UI_MODE_NIGHT_YES : Configuration.UI_MODE_NIGHT_NO);
    ContextThemeWrapper made = new ContextThemeWrapper(this, R.style.Lidra);
    made.applyOverrideConfiguration(as);
    return DynamicColors.wrapContextIfAvailable(made);
  }

  private int[] colors(Context from) {
    int[] names = {
      com.google.android.material.R.attr.colorSurface, com.google.android.material.R.attr.colorSurfaceContainer, com.google.android.material.R.attr.colorSurfaceContainerHighest,
      androidx.appcompat.R.attr.colorPrimary, androidx.appcompat.R.attr.colorError, com.google.android.material.R.attr.colorOnSurface, com.google.android.material.R.attr.colorOnSurfaceVariant
    };
    int[] made = new int[names.length];
    for (int i = 0; i < names.length; i++) made[i] = MaterialColors.getColor(from, names[i], 0) & 0xffffff;
    return made;
  }

  /** Makes the window, and says how the phone looks now. */
  private void makes() {
    night = (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
    Context light = themed(false), dark = themed(true);
    Calls.context = night ? dark : light;
    Calls.density = getResources().getDisplayMetrics().density;
    under = new Box(0, Kind.ROOT);
    over = new Box(-1, Kind.ROOT);
    under.inner = new Holder(Calls.context, under);
    under.view = under.inner;
    whole = new Whole(Calls.context, over, under.inner);
    over.inner = whole;
    over.view = whole;
    setContentView(whole);
    ViewCompat.setOnApplyWindowInsetsListener(whole, (v, insets) -> {
      whole.free = insets.getInsets(WindowInsetsCompat.Type.systemBars() | WindowInsetsCompat.Type.displayCutout() | WindowInsetsCompat.Type.ime());
      whole.requestLayout();
      whole.tells();
      return WindowInsetsCompat.CONSUMED;
    });
    boolean calm = Settings.Global.getFloat(getContentResolver(), Settings.Global.ANIMATOR_DURATION_SCALE, 1) == 0;
    int[] first = colors(light), second = colors(dark);
    fills((night ? second : first)[0], (night ? second : first)[0], 0);
    Program.colored(first, second, night, calm);
  }

  /** Paints the whole window, also behind the phone's own bars. */
  void fills(int from, int end, float slant) {
    GradientDrawable made = new GradientDrawable();
    Calls.paints(made, from, end, slant);
    whole.setBackground(made);
    boolean light = MaterialColors.isColorLight(Calls.opaque(from));
    WindowCompat.getInsetsController(getWindow(), whole).setAppearanceLightStatusBars(light);
    WindowCompat.getInsetsController(getWindow(), whole).setAppearanceLightNavigationBars(light);
  }

  @Override
  public void onConfigurationChanged(Configuration now) {
    super.onConfigurationChanged(now);
    boolean dark = (now.uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
    if (dark == night && Calls.density == getResources().getDisplayMetrics().density) return;
    makes();
    Program.anew();
  }

  /* The program's own note says how the app was, so the phone keeps nothing of the views.
     That it hands this back is how the app knows who ended it. */
  @Override
  protected void onSaveInstanceState(Bundle kept) {
    kept.putBoolean("lidra", true);
  }

  @Override
  protected void onRestoreInstanceState(Bundle kept) {}

  // @spec PHONE-032
  @Override
  protected void onRestart() {
    super.onRestart();
    Program.over();
  }

  @Override
  protected void onStart() {
    super.onStart();
    Calls.seen(true);
  }

  @Override
  protected void onStop() {
    super.onStop();
    Calls.seen(false);
    if (isFinishing()) Program.over();
    else if (!isChangingConfigurations()) Program.aside();
  }

  @Override
  protected void onDestroy() {
    super.onDestroy();
    if (isFinishing()) Program.closes();
    Program.left();
  }
}
