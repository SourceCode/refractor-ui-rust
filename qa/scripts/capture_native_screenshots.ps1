# Automated Native GPUI Window Screenshot Capture for Refractor UI for Rust
# Launches real compiled Rust/GPUI native binaries on Windows DX12, waits for GPU presentation,
# captures the exact native window via Win32 PrintWindow (PW_RENDERFULLCONTENT), and saves PNGs.

param(
    [string]$OutDir = "docs/assets/native"
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
New-Item -ItemType Directory -Force -Path "qa/artifacts/native" | Out-Null

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class WinCapture {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    [DllImport("user32.dll")]
    public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

    [DllImport("user32.dll")]
    public static extern bool PrintWindow(IntPtr hWnd, IntPtr hdcBlt, uint nFlags);

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr value);

    public static bool CaptureHandle(IntPtr hWnd, string path) {
        try { SetProcessDpiAwarenessContext(new IntPtr(-4)); } catch {}
        if (hWnd == IntPtr.Zero) return false;
        RECT rc;
        if (!GetWindowRect(hWnd, out rc)) return false;
        int w = rc.Right - rc.Left;
        int h = rc.Bottom - rc.Top;
        if (w <= 0 || h <= 0) return false;
        SetForegroundWindow(hWnd);
        using (var bmp = new Bitmap(w, h, PixelFormat.Format32bppArgb)) {
            using (var g = Graphics.FromImage(bmp)) {
                IntPtr hdc = g.GetHdc();
                // PW_RENDERFULLCONTENT = 0x00000002 (captures DWM/DX12 swapchain cleanly)
                bool ok = PrintWindow(hWnd, hdc, 2);
                g.ReleaseHdc(hdc);
                if (!ok) {
                    g.CopyFromScreen(rc.Left, rc.Top, 0, 0, new Size(w, h));
                }
            }
            bmp.Save(path, ImageFormat.Png);
            return true;
        }
    }
}
"@ -ReferencedAssemblies System.Drawing

function Capture-NativeApp {
    param(
        [string]$ExePath,
        [string[]]$Arguments,
        [string]$OutFile
    )
    Write-Host "Capturing $OutFile from $ExePath $($Arguments -join ' ') ..."
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $ExePath
    if ($Arguments -and $Arguments.Count -gt 0) {
        $psi.Arguments = ($Arguments -join " ")
    }
    $psi.UseShellExecute = $false
    $proc = [System.Diagnostics.Process]::Start($psi)
    try {
        $deadline = (Get-Date).AddSeconds(15)
        $hwnd = [IntPtr]::Zero
        while ((Get-Date) -lt $deadline) {
            $proc.Refresh()
            if ($proc.HasExited) { break }
            if ($proc.MainWindowHandle -ne [IntPtr]::Zero) {
                $hwnd = $proc.MainWindowHandle
                break
            }
            Start-Sleep -Milliseconds 150
        }
        if ($hwnd -eq [IntPtr]::Zero) {
            Write-Warning "Window handle not found for $OutFile"
            return $false
        }
        # Allow GPUI/DX12 frames to settle and retry capture if needed
        $dest = Join-Path $OutDir $OutFile
        $ok = $false
        for ($attempt = 1; $attempt -le 5; $attempt++) {
            Start-Sleep -Milliseconds 1200
            $ok = [WinCapture]::CaptureHandle($hwnd, $dest)
            if ($ok -and (Test-Path $dest) -and ((Get-Item $dest).Length -gt 8000)) {
                break
            }
        }
        if ($ok -and (Test-Path $dest)) {
            Copy-Item -Force $dest (Join-Path "qa/artifacts/native" $OutFile)
            $len = (Get-Item $dest).Length
            Write-Host "  Captured $dest ($len bytes)"
        }
        return $ok
    }
    finally {
        if (-not $proc.HasExited) {
            $proc.Kill()
            $proc.WaitForExit(3000) | Out-Null
        }
    }
}

# Build all native binaries first
cargo build --example parity_harness -p refractor-workbench
cargo build -p refractor-task-manager -p refractor-workbench -p refractor-studio-showcase

$parityExe = "target\debug\examples\parity_harness.exe"
Capture-NativeApp -ExePath $parityExe -Arguments @("--sheet", "1", "--theme", "alabaster") -OutFile "parity-sheet-1-alabaster.png" | Out-Null
Capture-NativeApp -ExePath $parityExe -Arguments @("--sheet", "1", "--theme", "obsidian")  -OutFile "parity-sheet-1-obsidian.png"  | Out-Null
Capture-NativeApp -ExePath $parityExe -Arguments @("--sheet", "2", "--theme", "alabaster") -OutFile "parity-sheet-2-alabaster.png" | Out-Null
Capture-NativeApp -ExePath $parityExe -Arguments @("--sheet", "2", "--theme", "obsidian")  -OutFile "parity-sheet-2-obsidian.png"  | Out-Null

Capture-NativeApp -ExePath "target\debug\refractor-task-manager.exe"    -Arguments @() -OutFile "task-manager-alabaster.png"    | Out-Null
Capture-NativeApp -ExePath "target\debug\refractor-workbench.exe"       -Arguments @() -OutFile "workbench-alabaster.png"       | Out-Null
Capture-NativeApp -ExePath "target\debug\refractor-studio-showcase.exe" -Arguments @() -OutFile "studio-showcase-alabaster.png" | Out-Null

# Also provide dark fallback aliases for suite/workbench previews if not separately parameterized
Copy-Item -Force (Join-Path $OutDir "parity-sheet-1-obsidian.png") (Join-Path $OutDir "workbench-obsidian.png")
Copy-Item -Force (Join-Path $OutDir "parity-sheet-2-obsidian.png") (Join-Path $OutDir "studio-showcase-obsidian.png")

Write-Host "Native GPUI screenshot capture complete."
