Add-Type -AssemblyName System.Drawing
$src = [System.Drawing.Image]::FromFile("C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli\shot_seg_default.png")
$rect = New-Object System.Drawing.Rectangle 60, 165, 660, 130
$crop = New-Object System.Drawing.Bitmap $rect.Width, $rect.Height
$g = [System.Drawing.Graphics]::FromImage($crop)
$g.DrawImage($src, (New-Object System.Drawing.Rectangle 0, 0, $rect.Width, $rect.Height), $rect, [System.Drawing.GraphicsUnit]::Pixel)
$big = New-Object System.Drawing.Bitmap ($rect.Width * 2), ($rect.Height * 2)
$g2 = [System.Drawing.Graphics]::FromImage($big)
$g2.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
$g2.DrawImage($crop, 0, 0, $big.Width, $big.Height)
$big.Save("C:\Users\Administrator\Doubao\chats\2026-12-13\new-chat\fululaohuangli\zoom_clock.png", [System.Drawing.Imaging.ImageFormat]::Png)
Write-Output "ok"