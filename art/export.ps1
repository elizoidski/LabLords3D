# Redraws assets/faces/*.png from rig.js and cast.js, using Edge as the renderer.
# Each character gets <name>.png (480 x 600) and two small patches: <name>_t.png (mouth open) and <name>_b.png (eyes shut).
$art = $PSScriptRoot
$out = Join-Path $art '..\assets\faces'
$tmp = Join-Path $env:TEMP 'lablords_faces'
$null = New-Item -ItemType Directory -Force $out, $tmp
Add-Type -AssemblyName System.Drawing
$names = @([regex]::Matches([IO.File]::ReadAllText("$art\cast.js"), '(?m)^  (\w+): \{') | ForEach-Object { $_.Groups[1].Value })
$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
$page = 'file:///' + (("$art\export.html" -replace '\\', '/') -replace ' ', '%20')
$h = 800 * [math]::Ceiling($names.Count / 5)
$frames = @(
  # frame, file suffix, then the patch area in the 480 x 600 picture: must match TALK and BLINK in src/faces.rs
  @{ f = 'none'; tag = ''; a = 0, 0, 480, 600 },
  @{ f = 'talk'; tag = '_t'; a = 152, 320, 176, 132 },
  @{ f = 'blink'; tag = '_b'; a = 152, 220, 176, 88 }
)
$runs = foreach ($k in $frames) {
  $p = Start-Process $edge -PassThru -ArgumentList '--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', '--allow-file-access-from-files', "--user-data-dir=`"$tmp\p_$($k.f)`"", "--window-size=3200,$h", '--virtual-time-budget=6000', "--screenshot=`"$tmp\s_$($k.f).png`"", "$($page)?f=$($k.f)"
  $null = $p.Handle
  $p
}
foreach ($p in $runs) { if (-not $p.WaitForExit(60000)) { Stop-Process -Id $p.Id; throw 'Edge timed out' } }
foreach ($k in $frames) {
  $sheet = [Drawing.Bitmap]::FromFile("$tmp\s_$($k.f).png")
  if ($sheet.Width -ne 3200 -or $sheet.Height -ne $h) { throw "sheet is $($sheet.Width) x $($sheet.Height), wanted 3200 x $h" }
  for ($i = 0; $i -lt $names.Count; $i++) {
    $small = New-Object Drawing.Bitmap 480, 600, ([Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $g = [Drawing.Graphics]::FromImage($small)
    $g.InterpolationMode = 'HighQualityBicubic'
    $g.PixelOffsetMode = 'HighQuality'
    $src = New-Object Drawing.Rectangle (640 * ($i % 5)), (800 * [math]::Floor($i / 5)), 640, 800
    $g.DrawImage($sheet, (New-Object Drawing.Rectangle 0, 0, 480, 600), $src, [Drawing.GraphicsUnit]::Pixel)
    $g.Dispose()
    $cut = $small.Clone((New-Object Drawing.Rectangle $k.a[0], $k.a[1], $k.a[2], $k.a[3]), $small.PixelFormat)
    $cut.Save((Join-Path $out "$($names[$i])$($k.tag).png"), [Drawing.Imaging.ImageFormat]::Png)
    $cut.Dispose()
    $small.Dispose()
  }
  $sheet.Dispose()
}
"$($names.Count) characters: $($names -join ', ')"
