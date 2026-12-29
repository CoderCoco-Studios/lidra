//! Microsoft's controls on Windows: docs/intent/native. What a screen reader would read
//! says what each is. The first run fetches them.
#![cfg(windows)]

mod common;
use common::*;
use std::process::Command;

const DESK: &str = include_str!("native/desk.lid");
const MANY: &str = include_str!("native/many.lid");

fn built(code: &str) -> Folder {
    let folder = Folder::with("try.lid", code);
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}{}", built.out, built.err);
    folder
}

/// Runs the app while a script of PowerShell does what a person would, with what
/// native/person.ps1 has for it. What the script says comes first, and then the errors.
fn seen(folder: &Folder, script: &str) -> String {
    folder.write("person.ps1", include_str!("native/person.ps1").replace("# SCRIPT", script));
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _alone = ONE.lock().unwrap_or_else(|other| other.into_inner());
    let ran = ran(Command::new("powershell").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "person.ps1"]).current_dir(&folder.0).env("LOCALAPPDATA", &folder.0).env_remove("LIDRA_ON"));
    (ran.out + &ran.err).replace("\r\n", "\n").trim_end().to_string()
}

// @spec NATIVE-042, NATIVE-044, NATIVE-045, NATIVE-046, NATIVE-050
#[test]
fn an_app_has_microsofts_controls_in_a_window_that_stays_where_it_stood() {
    let folder = built(DESK);
    assert!(folder.0.join("try_window/Microsoft.ui.xaml.dll").exists());
    let first = "
Wait { Find 'count 0' } 'the page'
$app.MainWindowTitle
$at = $tree.Current.BoundingRectangle; (Color ($at.X + $at.Width / 2) ($at.Y + $at.Height - 30)) -in '#202020', '#f3f3f3'
(Find 'Notes').Y -lt (Find 'count 0').Y -and (Find 'count 0').Y -lt (Find 'Note' 'Edit').Y
Keys '^n'; Wait { Find 'count 1' } 'one more'; Keys '{F5}'; Wait { Find 'count 2' } 'two more'
Click 'Note' 'Edit'; Keys 'kk'; Wait { Find 'kept kk' } 'what was typed'; (Find 'count 2').Kind
Keys '^n'; Wait { Find 'count 3' } 'three more'; Click 'Counts'; Wait { -not (Find 'Note' 'Edit') } 'the other tab'; Keys 'k'; Wait { Find 'count 4' } 'four more'
[void][Hand]::MoveWindow($window, 60, 40, 700, 500, $true); Start-Sleep 1
Close; Ends";
    assert_eq!(seen(&folder, first), "Desk\nTrue\nTrue\nText\n0");
    let again = "
Wait { Find 'count 0' } 'the page'
$at = $tree.Current.BoundingRectangle; \"$($at.X) $($at.Y) $($at.Width) $($at.Height)\"
Close; Ends";
    assert_eq!(seen(&folder, again), "60 40 700 500\n0");
}

/// Whoever uses this computer has other windows. What the person here types and presses must
/// not reach them, also when the app ends in the middle.
#[test]
fn nothing_reaches_a_window_of_somebody_else() {
    let folder = built(DESK);
    folder.write("other.ps1", include_str!("native/other.ps1"));
    let does = "
Wait { Find 'count 0' } 'the page'
$other = Start-Process powershell -PassThru -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', 'other.ps1'
function Tried($does) { try { & $does; 'done' } catch { \"$_\" } }
function Theirs { for ($i = 0; $i -lt 100 -and [Hand]::GetForegroundWindow() -ne $their; $i++) { [Hand]::keybd_event(0x87, 0, 0, 0); [Hand]::keybd_event(0x87, 0, 2, 0); [void][Hand]::SetForegroundWindow($their); Start-Sleep -Milliseconds 30 } }
try {
  Wait { Get-Content there.txt } 'the other window'
  $their = [IntPtr][long](Get-Content there.txt)
  Theirs; Tried { Mine }
  Tried { Click 'Counts' }
  Tried { Wheel 3 }
  Theirs; $app.Kill(); [void]$app.WaitForExit(5000)
  Tried { Keys '^aopen sesame{ENTER}' }
  Tried { Press 400 400 }
  Tried { Wheel 3 }
  Start-Sleep 1; Test-Path caught.txt
  if ([Hand]::GetForegroundWindow() -eq $their) { [System.Windows.Forms.SendKeys]::SendWait('z') }
  Wait { Get-Content caught.txt } 'the other window to write down a key'; Get-Content caught.txt
} finally { $other.Kill() }";
    let (front, under, ended) = ("another window is in front", "another window is under the mouse", "the app has ended");
    assert_eq!(seen(&folder, does), format!("{front}\n{under}\n{under}\n{ended}\n{ended}\n{ended}\nFalse\nZ"));
}

// @spec NATIVE-003, NATIVE-010, PLACE-030
#[test]
fn each_element_is_a_control_and_reaches_the_program() {
    let folder = built(&MANY.replace("on phone", "on native window"));
    let does = "
Wait { Find 'said nothing' } 'the page'
$kinds = See
foreach ($name in 'Back', 'Light', 'Refuse', 'More', 'Size', 'Done', 'Note', 'Card') { $name + ' ' + (($kinds | Where-Object { $_.Name -eq $name -and $_.Kind -ne 'Text' }).Kind -join ' ') }
$words = Find 'said nothing'; Color ($words.X + 4) ($words.Y - 4)
Click 'that' 'Hyperlink'; Wait { Find 'said link' } 'the link'
Click 'Card' 'Button'; Wait { Find 'said card' } 'the tile'
Click 'More' 'Button'; Click 'Second' 'Button'; Wait { Find 'said second' } 'the menu'
Click 'Light' 'Button'; Wait { Find 'Picked' } 'the switch'
Click 'Note' 'Edit'; Keys 'Milk{ENTER}'; Wait { Find 'said entered Milk' } 'the field'
Click 'Refuse' 'Button'; Wait { Find 'This is not allowed: never.' } 'the refusal'
Click 'Back' 'Button'; Wait { Find 'said back' } 'back'
Wheel 10; Click 'Ask' 'Button'; Click 'Yes' 'Button'; Keys '{ESC}'; Wait { -not (Find 'Yes') } 'the sheet to go'
Click 'Pop' 'Button'; Wait { Find 'popped' } 'the box'; Keys '{ESC}'; Wait { -not (Find 'popped') } 'the box to go'
Wheel -10; Wait { Find 'said yes' } 'what the sheet said'
Close; Ends";
    assert_eq!(seen(&folder, does), "Back Button\nLight Button\nRefuse Button\nMore Button\nSize Slider\nDone ProgressBar\nNote Edit\nCard Button\n#224466\n0");
}

// @spec PICK-002, PICK-005, NATIVE-051, NATIVE-052
#[test]
fn tabs_choices_days_and_secrets_are_microsofts() {
    let folder = Folder::with("try.lid", &include_str!("pickers/task.lid").replace("on page, terminal, window", "on native window").replace("Task ", "Try ").replace("Task)", "Try)"));
    folder.write("red.png", include_bytes!("page/red.png"));
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}{}", built.out, built.err);
    let does = "
Wait { Find 'Repeat' 'ComboBox' } 'the page'
foreach ($name in 'Tasks', 'Account', 'Repeat', 'Due') { $name + ' ' + ((See | Where-Object { $_.Name -eq $name -and $_.Kind -ne 'Text' }).Kind) }
$tab = Find 'Account' 'ListItem'; $words = Find 'Account' 'Text'; $tab.X + $tab.W -gt $words.X + 40
foreach ($pick in @('{DOWN}', 'Daily'), @('{UP}', 'Never'), @('{DOWN}', 'Daily'), @('{UP}', 'Never'), @('{DOWN}', 'Daily')) {
  Click 'Repeat' 'ComboBox'; Start-Sleep 1; Keys ($pick[0] + '{ENTER}')
  Wait { (Find 'Repeat' 'ComboBox').One.GetCurrentPattern([System.Windows.Automation.SelectionPattern]::Pattern).Current.GetSelection()[0].Current.Name -eq $pick[1] } 'the choice'
}
Click 'Due' 'Button'; Click '15' 'DataItem'; Wait { See | Where-Object { $_.Name -match '15' -and $_.Kind -eq 'Text' } } 'the day'
Click 'Account' 'ListItem'; Click 'Password' 'Edit'; Keys 'open sesame{ENTER}'; Wait { Find 'open sesame' 'Text' } 'the secret'
foreach ($word in 'first try', 'one more', 'the third', 'number four', 'last') { Keys ('^a' + $word + '{ENTER}'); Wait { Find $word 'Text' } $word }
Find 'Password' 'Edit' | ForEach-Object { $_.One.Current.IsPassword }
Close; Ends";
    assert_eq!(seen(&folder, does), "Tasks ListItem\nAccount ListItem\nRepeat ComboBox\nDue Button\nTrue\nTrue\n0");
}
