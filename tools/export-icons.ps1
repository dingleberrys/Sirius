# Rebuild the PNG exports and the compact 20px opacity masks embedded in Sirius.
using namespace System.Windows
using namespace System.Windows.Media
using namespace System.Windows.Media.Imaging

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName WindowsBase, PresentationCore, PresentationFramework
$root = Join-Path $PSScriptRoot '../assets/icons'
$png = Join-Path $root 'png'
$null = New-Item -ItemType Directory -Path $png -Force
$names = 'folder', 'chat', 'pinned', 'mcps', 'new-chat', 'search', 'filter', 'sidebar'
$sheetWidth = $names.Count * 140
$masks = [System.Collections.Generic.List[byte]]::new()

function Save-IconImage($bitmap, $file) {
    $encoder = [PngBitmapEncoder]::new()
    $encoder.Frames.Add([BitmapFrame]::Create($bitmap))
    $stream = [IO.File]::Create($file)
    try { $encoder.Save($stream) } finally { $stream.Dispose() }
}

function New-IconBitmap($size, $brush) {
    $pen = [Pen]::new($brush, [double]::Parse($svg.svg.'stroke-width', [Globalization.CultureInfo]::InvariantCulture))
    $pen.StartLineCap = $pen.EndLineCap = [PenLineCap]::Round
    $pen.LineJoin = [PenLineJoin]::Round
    $visual = [DrawingVisual]::new()
    $dc = $visual.RenderOpen()
    $dc.PushTransform([ScaleTransform]::new($size/24, $size/24))
    $dc.DrawGeometry($null, $pen, [Geometry]::Parse($svg.svg.path.d))
    $dc.Pop()
    $dc.Close()
    $image = [RenderTargetBitmap]::new($size, $size, 96, 96, [PixelFormats]::Pbgra32)
    $image.Render($visual)
    return $image
}

$sheet = [DrawingVisual]::new()
$preview = $sheet.RenderOpen()
$preview.DrawRectangle([BrushConverter]::new().ConvertFromString('#151419'), $null, [Rect]::new(0,0,$sheetWidth,164))
$ink = [BrushConverter]::new().ConvertFromString('#D3CBE6')
$label = [BrushConverter]::new().ConvertFromString('#A9A3B5')
foreach ($name in $names) {
    [xml]$svg = Get-Content -Raw -LiteralPath (Join-Path $root "$name.svg")
    $image = New-IconBitmap 96 $ink
    Save-IconImage $image (Join-Path $png "$name.png")
    $center = 70 + 140 * $names.IndexOf($name)
    $preview.DrawImage((New-IconBitmap 48 $ink), [Rect]::new(($center-24),36,48,48))
    $text = [FormattedText]::new([string]$svg.svg.title, [Globalization.CultureInfo]::InvariantCulture, [FlowDirection]::LeftToRight, [Typeface]::new('Segoe UI'), 17, $label, 1)
    $preview.DrawText($text, [Point]::new(($center - $text.Width/2),104))

    # Average 6x6 samples for each pixel so thin curves stay smooth at 20px.
    $source = New-IconBitmap 120 ([Brushes]::White)
    $pixels = [byte[]]::new(120*120*4)
    $source.CopyPixels($pixels,480,0)
    for ($y=0; $y -lt 120; $y+=6) {
        for ($x=0; $x -lt 120; $x+=6) {
            $sum=0
            for ($j=0; $j -lt 6; $j++) {
                for ($i=0; $i -lt 6; $i++) {
                    $sum += $pixels[(($y+$j)*120+$x+$i)*4+3]
                }
            }
            $masks.Add([byte]($sum/36))
        }
    }
}
$preview.Close()
$bitmap = [RenderTargetBitmap]::new($sheetWidth,164,96,96,[PixelFormats]::Pbgra32)
$bitmap.Render($sheet)
Save-IconImage $bitmap (Join-Path $root 'preview.png')
[IO.File]::WriteAllBytes((Join-Path $root 'sidebar.alpha'),$masks.ToArray())
