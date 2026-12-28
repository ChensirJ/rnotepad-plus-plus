$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$reader = [IO.StreamReader]::new([Console]::OpenStandardInput(), [Text.Encoding]::UTF8)
$script:remaining = $reader.ReadToEnd()
$reader.Dispose()
$script:logPath = $env:RNP_PRINT_LOG
function Write-PrintLog([string]$message) {
    [Console]::Error.WriteLine("RNP_PRINT_DEBUG $message")
    if (-not [string]::IsNullOrWhiteSpace($script:logPath)) {
        Add-Content -LiteralPath $script:logPath -Value $message -Encoding UTF8
    }
}
Write-PrintLog "script start text_length=$($script:remaining.Length) target=$($env:RNP_PRINT_TARGET)"
$document = [Drawing.Printing.PrintDocument]::new()
$document.DocumentName = 'rnotepad++ document'
$font = [Drawing.Font]::new('Consolas', 11)
$format = [Drawing.StringFormat]::new([Drawing.StringFormat]::GenericTypographic)
$format.FormatFlags = $format.FormatFlags -bor [Drawing.StringFormatFlags]::LineLimit
$document.add_PrintPage({
    param($sender, $page)
    try {
        Write-PrintLog "PrintPage page=$($page.PageSettings.PrintableArea.Width)x$($page.PageSettings.PrintableArea.Height) remaining=$($script:remaining.Length)"
        $chars = 0
        $lines = 0
        $bounds = [Drawing.RectangleF]$page.MarginBounds
        $null = $page.Graphics.MeasureString($script:remaining, $font, $bounds.Size, $format, [ref]$chars, [ref]$lines)
        if ($script:remaining.Length -gt 0 -and $chars -eq 0) { throw 'No text fits inside the printer margins' }
        $page.Graphics.DrawString($script:remaining.Substring(0, $chars), $font, [Drawing.Brushes]::Black, $bounds, $format)
        $script:remaining = $script:remaining.Substring($chars)
        $page.HasMorePages = $script:remaining.Length -gt 0
        Write-PrintLog "PrintPage done has_more=$($page.HasMorePages)"
    } catch {
        Write-PrintLog "PrintPage error: $($_.Exception.ToString())"
        throw
    }
})
$dialog = [Windows.Forms.PrintDialog]::new()
try {
    $dialog.Document = $document
    $dialog.UseEXDialog = $false
    if ($dialog.ShowDialog() -ne [Windows.Forms.DialogResult]::OK) {
        Write-PrintLog 'dialog cancelled'
        exit 2
    }
    Write-PrintLog "dialog OK printer=$($document.PrinterSettings.PrinterName) isvalid=$($document.PrinterSettings.IsValid)"
    if (-not [string]::IsNullOrWhiteSpace($env:RNP_PRINT_TARGET)) {
        $document.PrintController = [Drawing.Printing.StandardPrintController]::new()
        $document.PrinterSettings.PrintToFile = $true
        $document.PrinterSettings.PrintFileName = $env:RNP_PRINT_TARGET
    }
    $document.Print()
    Write-PrintLog "Print returned"
} catch {
    Write-PrintLog "print error: $($_.Exception.ToString())"
    throw
} finally {
    $dialog.Dispose()
    $format.Dispose()
    $font.Dispose()
    $document.Dispose()
}
