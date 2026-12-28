$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$reader = [IO.StreamReader]::new([Console]::OpenStandardInput(), [Text.Encoding]::UTF8)
$script:remaining = $reader.ReadToEnd()
$reader.Dispose()
$document = [Drawing.Printing.PrintDocument]::new()
$document.DocumentName = 'rnotepad++ document'
$font = [Drawing.Font]::new('Consolas', 11)
$format = [Drawing.StringFormat]::new([Drawing.StringFormat]::GenericTypographic)
$format.FormatFlags = $format.FormatFlags -bor [Drawing.StringFormatFlags]::LineLimit
$document.add_PrintPage({
    param($sender, $page)
    $chars = 0
    $lines = 0
    $bounds = [Drawing.RectangleF]$page.MarginBounds
    $null = $page.Graphics.MeasureString($script:remaining, $font, $bounds.Size, $format, [ref]$chars, [ref]$lines)
    if ($script:remaining.Length -gt 0 -and $chars -eq 0) { throw 'No text fits inside the printer margins' }
    $page.Graphics.DrawString($script:remaining.Substring(0, $chars), $font, [Drawing.Brushes]::Black, $bounds, $format)
    $script:remaining = $script:remaining.Substring($chars)
    $page.HasMorePages = $script:remaining.Length -gt 0
})
$dialog = [Windows.Forms.PrintDialog]::new()
try {
    $dialog.Document = $document
    $dialog.UseEXDialog = $false
    if (-not [string]::IsNullOrWhiteSpace($env:RNP_PRINT_TARGET)) {
        $document.PrintController = [Drawing.Printing.StandardPrintController]::new()
        $document.PrinterSettings.PrintToFile = $true
        $document.PrinterSettings.PrintFileName = $env:RNP_PRINT_TARGET
    }
    if ($dialog.ShowDialog() -ne [Windows.Forms.DialogResult]::OK) { exit 2 }
    $document.Print()
} finally {
    $dialog.Dispose()
    $format.Dispose()
    $font.Dispose()
    $document.Dispose()
}
