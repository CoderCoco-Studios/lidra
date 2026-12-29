# What a person does with an app on Windows, and what a screen reader reads of it.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing, System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Hand {
  [DllImport("user32")] public static extern bool SetProcessDpiAwarenessContext(IntPtr how);
  [DllImport("user32")] public static extern bool SetForegroundWindow(IntPtr window);
  [DllImport("user32")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32")] public static extern void mouse_event(uint what, int x, int y, int data, IntPtr more);
  [DllImport("user32")] public static extern void keybd_event(byte key, byte code, uint how, IntPtr more);
  [DllImport("user32")] public static extern bool MoveWindow(IntPtr window, int x, int y, int w, int h, bool draw);
  [DllImport("user32")] public static extern bool PostMessage(IntPtr window, uint what, IntPtr a, IntPtr b);
}
'@
[void][Hand]::SetProcessDpiAwarenessContext([IntPtr](-4))
$all = [System.Windows.Automation.Condition]::TrueCondition
$app = Start-Process -FilePath .\try_window\try.exe -PassThru -RedirectStandardError errors.txt -RedirectStandardOutput out.txt
$null = $app.Handle

function Wait($what, $for, $seconds = 30) {
  $end = (Get-Date).AddSeconds($seconds)
  while ((Get-Date) -lt $end) {
    try { if (& $what) { return } } catch { }
    Start-Sleep -Milliseconds 60
  }
  Write-Output "waited in vain for $for"
}
function Window { $app.Refresh(); $app.MainWindowHandle }
Wait { $app.HasExited -or (Window) -ne 0 } 'the window'
if ($app.HasExited) { "The app ended with $($app.ExitCode)."; Get-Content errors.txt; exit 1 }
$window = Window
$tree = [System.Windows.Automation.AutomationElement]::FromHandle($window)

# Every control in the window, with what it is, its name and its place inside the window.
function See {
  $frame = $tree.Current.BoundingRectangle
  foreach ($one in $tree.FindAll([System.Windows.Automation.TreeScope]::Descendants, $all)) {
    try { $now = $one.Current } catch { continue }
    if (-not $now.Name -or $now.IsOffscreen) { continue }
    $at = $now.BoundingRectangle
    [pscustomobject]@{ Kind = $now.ControlType.ProgrammaticName -replace 'ControlType.', ''; Name = $now.Name; X = $at.X; Y = $at.Y; W = $at.Width; H = $at.Height; One = $one }
  }
}
function Find($name, $kind = '*') { See | Where-Object { $_.Name -eq $name -and $_.Kind -like $kind } | Select-Object -Last 1 }
function Front {
  for ($i = 0; $i -lt 100 -and [Hand]::GetForegroundWindow() -ne $window; $i++) {
    [Hand]::keybd_event(0x87, 0, 0, 0); [Hand]::keybd_event(0x87, 0, 2, 0)
    [void][Hand]::SetForegroundWindow($window); Start-Sleep -Milliseconds 30
  }
}
function Press($x, $y) {
  Front
  [void][Hand]::SetCursorPos([int]$x, [int]$y); Start-Sleep -Milliseconds 80
  [Hand]::mouse_event(2, 0, 0, 0, 0); Start-Sleep -Milliseconds 40; [Hand]::mouse_event(4, 0, 0, 0, 0); Start-Sleep -Milliseconds 80
}
function Click($name, $kind = '*') {
  Wait { Find $name $kind } "$name to press"
  $one = Find $name $kind
  if ($one) { Press ($one.X + $one.W / 2) ($one.Y + $one.H / 2) }
}
function Keys($keys) { Front; [System.Windows.Forms.SendKeys]::SendWait($keys); Start-Sleep -Milliseconds 60 }
function Wheel($down) {
  $frame = $tree.Current.BoundingRectangle
  Front
  [void][Hand]::SetCursorPos([int]($frame.X + $frame.Width / 2), [int]($frame.Y + $frame.Height / 2)); Start-Sleep -Milliseconds 80
  [Hand]::mouse_event(0x800, 0, 0, -120 * $down, 0); Start-Sleep -Milliseconds 600
}
function Held($name) { (Find $name).One.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value }
function Color($x, $y) {
  $dot = New-Object System.Drawing.Bitmap 1, 1
  $from = [System.Drawing.Graphics]::FromImage($dot)
  $from.CopyFromScreen([int]$x, [int]$y, 0, 0, (New-Object System.Drawing.Size 1, 1))
  '#{0:x2}{1:x2}{2:x2}' -f $dot.GetPixel(0, 0).R, $dot.GetPixel(0, 0).G, $dot.GetPixel(0, 0).B
}
function Shot($name) {
  $size = [System.Windows.Forms.SystemInformation]::VirtualScreen
  $all = New-Object System.Drawing.Bitmap $size.Width, $size.Height
  [System.Drawing.Graphics]::FromImage($all).CopyFromScreen(0, 0, 0, 0, $all.Size)
  $all.Save("$PWD\$name.png")
}
function Close { [void][Hand]::PostMessage($window, 0x10, 0, 0) }
function Ends { if ($app.WaitForExit(20000)) { $app.ExitCode } else { $app.Kill(); 'still there' } }

try {
# SCRIPT
} catch { Write-Output "the person met: $_ $($_.InvocationInfo.PositionMessage)" }
if (-not $app.HasExited) { Shot 'left'; $app.Kill() }
Write-Output (Get-Content errors.txt -Raw)
