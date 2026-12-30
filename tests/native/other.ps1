# A window of somebody else, over all others, which writes down what reaches it.
Add-Type -AssemblyName System.Windows.Forms
$form = New-Object System.Windows.Forms.Form -Property @{ Text = 'Other'; TopMost = $true; WindowState = 'Maximized' }
$box = New-Object System.Windows.Forms.TextBox -Property @{ Multiline = $true; Dock = 'Fill' }
$caught = { param($from, $what) Add-Content caught.txt ('' + $what.KeyCode + $what.Button) }
# F24 is what a person presses here before a window may come to the front. It does nothing.
$box.add_KeyDown({ param($from, $what) if ($what.KeyCode -ne 'F24') { & $caught $from $what } })
$box.add_MouseDown($caught)
$box.add_MouseWheel($caught)
$form.Controls.Add($box)
$form.add_Shown({ $form.Activate(); [void]$box.Focus(); Set-Content there.txt ([long]$form.Handle) })
[void]$form.ShowDialog()
