import sys
way = sys.argv[1]
path = "src/library/native/screens/native_windows.c"
code = open(path, encoding="utf-8", newline="").read()
def swap(old, new):
    global code
    assert code.count(old) == 1, old
    code = code.replace(old, new)
if way in ("panel", "both"):
    swap("""HorizontalAlignment='Stretch'>" WN_LABEL("ComboBox") "</ComboBox>""", """HorizontalAlignment='Stretch'><ComboBox.ItemsPanel><ItemsPanelTemplate><StackPanel/></ItemsPanelTemplate></ComboBox.ItemsPanel>" WN_LABEL("ComboBox") "</ComboBox>""")
if way in ("plain", "both"):
    swap("""void *one = wn_load(it->kind == TT_TABS ? "<SelectorBarItem/>" : "<ComboBoxItem/>", it->kind == TT_TABS ? &WN_TAB : &WN_OBJECT);""", """void *one = it->kind == TT_TABS ? wn_load("<SelectorBarItem/>", &WN_TAB) : wn_boxed(words);""")
    swap("""    if (it->kind == TT_TABS) wn_writes(one, &WN_TAB, 7, words);
    else {
      void *boxed = wn_boxed(words);
      WN(one, WN_CONTENT, 7, (void *, void *), boxed);
      WN_LET(boxed);
    }
""", """    if (it->kind == TT_TABS) wn_writes(one, &WN_TAB, 7, words);
""")
open(path, "w", encoding="utf-8", newline="").write(code)
