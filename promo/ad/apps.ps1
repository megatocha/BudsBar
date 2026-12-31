# Saves the icons of the apps in the Start menu, as this Windows shows them. Called by icons.mjs.
#   ./promo/ad/apps.ps1 <folder>
param([Parameter(Mandatory)][string]$Folder)
Add-Type -ReferencedAssemblies System.Drawing @'
using System; using System.Drawing; using System.Drawing.Imaging; using System.Runtime.InteropServices;
public static class Apps {
    [StructLayout(LayoutKind.Sequential)] struct Size2 { public int W, H; }
    [StructLayout(LayoutKind.Sequential)] struct Dib { public int Type, Width, Height, Stride; public short Planes, Bits; public IntPtr Data; }
    [ComImport, Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IFactory { void GetImage(Size2 size, int flags, out IntPtr bitmap); }
    [DllImport("shell32.dll", CharSet = CharSet.Unicode, PreserveSig = false)]
    static extern void SHCreateItemFromParsingName(string name, IntPtr context, ref Guid id, [MarshalAs(UnmanagedType.Interface)] out IFactory item);
    [DllImport("gdi32.dll")] static extern int GetObject(IntPtr h, int size, out Dib dib);
    [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr h);
    public static void Save(string app, string file) {
        IFactory item; IntPtr h; Dib dib; Guid id = typeof(IFactory).GUID;
        SHCreateItemFromParsingName("shell:AppsFolder\\" + app, IntPtr.Zero, ref id, out item);
        item.GetImage(new Size2 { W = 128, H = 128 }, 4, out h); // 4: the icon, not a preview
        GetObject(h, Marshal.SizeOf(typeof(Dib)), out dib);
        using (var seen = new Bitmap(dib.Width, dib.Height, dib.Stride, PixelFormat.Format32bppPArgb, dib.Data))
        using (var copy = new Bitmap(seen)) { copy.RotateFlip(RotateFlipType.RotateNoneFlipY); copy.Save(file, ImageFormat.Png); }
        DeleteObject(h);
    }
}
'@
$apps = @{
    edge = 'MSEdge'; explorer = 'Microsoft.Windows.Explorer'; store = 'Microsoft.WindowsStore_8wekyb3d8bbwe!App'
    settings = 'windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel'
    calculator = 'Microsoft.WindowsCalculator_8wekyb3d8bbwe!App'; notepad = 'Microsoft.WindowsNotepad_8wekyb3d8bbwe!App'
    snipping = 'Microsoft.ScreenSketch_8wekyb3d8bbwe!App'; terminal = 'Microsoft.WindowsTerminal_8wekyb3d8bbwe!App'
    security = 'Microsoft.SecHealthUI_8wekyb3d8bbwe!SecHealthUI'; panel = 'Microsoft.Windows.ControlPanel'
    started = 'MicrosoftWindows.Client.CBS_cw5n1h2txyewy!WebExperienceHost'; backup = 'MicrosoftWindows.Client.CBS_cw5n1h2txyewy!WindowsBackup'
}
[void](New-Item -ItemType Directory -Force $Folder)
$Folder = (Resolve-Path $Folder).Path
foreach ($name in $apps.Keys) { [Apps]::Save($apps[$name], (Join-Path $Folder "$name.png")) }
