package lidra;
import android.os.*; import android.view.*; import android.widget.*; import android.text.*; import java.util.*; import org.json.*;
import com.google.android.material.button.MaterialButton; import com.google.android.material.materialswitch.MaterialSwitch; import com.google.android.material.textfield.*;
public final class Main extends androidx.appcompat.app.AppCompatActivity {
  final Map<Integer, View> all = new HashMap<>(); final Map<Integer, ViewGroup> hosts = new HashMap<>(); int count; boolean drawing;
  final Handler main = new Handler(Looper.getMainLooper());
  public void onCreate(Bundle kept) { super.onCreate(kept); ScrollView s = new ScrollView(this); s.setFillViewport(true); s.setFitsSystemWindows(true); setContentView(s); hosts.put(0, s); Program.start(this, getFilesDir().getPath()); }
  void show(byte[] words) { main.post(() -> { try { if (words == null) tell("Hello", new JSONObject().put("address", "")); else apply(new JSONArray(new String(words, "UTF-8"))); } catch (Exception e) { throw new RuntimeException(e); } }); }
  void tell(String what, JSONObject holds) { try { Program.tell(new JSONObject().put("count", what.equals("Hello") ? 0 : ++count).put("what", new JSONObject().put(what, holds)).toString().getBytes("UTF-8")); } catch (Exception e) { throw new RuntimeException(e); } }
  void tell(String what, int id, String name, Object value) { try { JSONObject h = new JSONObject().put("element", id); if (name != null) h.put(name, value); if (what.equals("Pressed")) h.put("part", JSONObject.NULL); tell(what, h); } catch (JSONException e) { throw new RuntimeException(e); } }
  int dp(float n) { return Math.round(n * getResources().getDisplayMetrics().density); }
  void apply(JSONArray orders) throws JSONException { drawing = true;
    for (int i = 0; i < orders.length(); i++) { JSONObject o = orders.getJSONObject(i); String what = o.keys().next(); JSONObject h = o.optJSONObject(what);
      if (what.equals("Add")) add(h.getInt("element"), h.getJSONObject("shows")); else if (what.equals("Change")) set(h.getInt("element"), h.getJSONObject("shows"));
      else if (what.equals("Gone")) { View v = all.remove(h.getInt("element")); if (v != null && v.getParent() != null) ((ViewGroup) v.getParent()).removeView(v); }
      else if (what.equals("Move")) { ViewGroup g = hosts.get(h.getInt("inside")); JSONArray order = h.getJSONArray("order"); int keep = g.getTag() == null ? 0 : (Integer) g.getTag(); while (g.getChildCount() > keep) g.removeViewAt(keep);
        for (int j = 0; j < order.length(); j++) { View v = all.get(order.getInt(j)); if (v.getParent() != null) ((ViewGroup) v.getParent()).removeView(v); g.addView(v); } } }
    drawing = false; }
  void add(int id, JSONObject shows) throws JSONException { String kind = shows.keys().next(); JSONObject h = shows.getJSONObject(kind); View v;
    switch (kind) {
      case "Page": { LinearLayout p = new LinearLayout(this); p.setOrientation(LinearLayout.VERTICAL); com.google.android.material.appbar.MaterialToolbar bar = new com.google.android.material.appbar.MaterialToolbar(this); p.addView(bar); LinearLayout in = new LinearLayout(this); in.setPadding(dp(16), dp(8), dp(16), dp(16)); p.addView(in); hosts.put(id, in); v = p; break; }
      case "Room": { LinearLayout r = new LinearLayout(this); boolean across = h.getBoolean("across"); r.setOrientation(across ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL); if (across) r.setGravity(Gravity.CENTER_VERTICAL); android.graphics.drawable.GradientDrawable d = new android.graphics.drawable.GradientDrawable(); d.setSize(dp(8), dp(12)); r.setDividerDrawable(d); r.setShowDividers(LinearLayout.SHOW_DIVIDER_MIDDLE); hosts.put(id, r); v = r; break; }
      case "Field": { TextInputLayout f = new TextInputLayout(this); TextInputEditText e = new TextInputEditText(f.getContext()); e.setSingleLine(); e.setMinWidth(dp(180)); f.addView(e);
        e.addTextChangedListener(new TextWatcher() { public void beforeTextChanged(CharSequence s, int a, int b, int c) {} public void onTextChanged(CharSequence s, int a, int b, int c) {} public void afterTextChanged(Editable s) { if (!drawing) tell("Changed", id, "text", s.toString()); } });
        e.setOnEditorActionListener((t, a, k) -> { if (k == null || k.getAction() == KeyEvent.ACTION_DOWN) tell("Entered", id, null, null); return true; }); v = f; break; }
      case "Button": { int style = h.getString("tone").equals("Strong") ? com.google.android.material.R.attr.materialButtonStyle : h.getString("tone").equals("Quiet") ? com.google.android.material.R.attr.borderlessButtonStyle : com.google.android.material.R.attr.materialButtonOutlinedStyle; MaterialButton b = new MaterialButton(this, null, style); b.setOnClickListener(x -> tell("Pressed", id, null, null)); v = b; break; }
      case "Toggle": { MaterialSwitch s = new MaterialSwitch(this); s.setOnClickListener(x -> tell("Pressed", id, null, null)); v = s; break; }
      default: v = new TextView(this); ((TextView) v).setTextSize(16);
    }
    v.setId(View.generateViewId()); all.put(id, v); set(id, shows); }
  void set(int id, JSONObject shows) throws JSONException { String kind = shows.keys().next(); JSONObject h = shows.getJSONObject(kind); View v = all.get(id);
    switch (kind) { case "Page": ((com.google.android.material.appbar.MaterialToolbar) ((ViewGroup) v).getChildAt(0)).setTitle(h.getString("title")); break; case "Room": break;
      case "Field": { TextInputLayout f = (TextInputLayout) v; f.setHint(h.getString("label")); String t = h.getString("text"); if (!f.getEditText().getText().toString().equals(t)) { f.getEditText().setText(t); f.getEditText().setSelection(t.length()); } break; }
      case "Button": ((MaterialButton) v).setText(h.getString("label")); break; case "Toggle": ((MaterialSwitch) v).setText(h.getString("label")); ((MaterialSwitch) v).setChecked(h.optBoolean("on")); break;
      default: ((TextView) v).setText(h.optString("words", kind)); } }
}
