param([string]$Out = "shot.png", [int]$Tries = 4)
# 连截几次，取第一张底部没有白块的（PrintWindow 偶发白块）
Add-Type -AssemblyName System.Drawing
$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $dir
for ($i = 1; $i -le $Tries; $i++) {
  & powershell -NoProfile -File "$dir\cap.ps1" -Out $Out | Out-Null
  Start-Sleep -Milliseconds 250
  $bmp = [System.Drawing.Bitmap]::FromFile((Resolve-Path $Out))
  $w = $bmp.Width; $h = $bmp.Height
  $white = 0; $total = 0
  for ($y = [int]($h * 0.965); $y -lt $h - 1; $y += 2) {
    for ($x = 20; $x -lt $w - 20; $x += 7) {
      $c = $bmp.GetPixel($x, $y); $total++
      if ($c.R -gt 246 -and $c.G -gt 246 -and $c.B -gt 246) { $white++ }
    }
  }
  $bmp.Dispose()
  $ratio = if ($total -gt 0) { $white / $total } else { 0 }
  Write-Output ("try {0}: {1} white-ratio {2:P0}" -f $i, $Out, $ratio)
  if ($ratio -lt 0.25) { break }
}