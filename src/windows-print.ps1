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
        $bounds = [Drawing.RectangleF]$page.MarginBounds
        $page.Graphics.DrawString($script:remaining, $font, [Drawing.Brushes]::Black, $bounds, $format)
        $script:remaining = ''
        $page.HasMorePages = $false
        Write-PrintLog 'PrintPage done'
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
