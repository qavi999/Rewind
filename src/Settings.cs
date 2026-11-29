using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Web.Script.Serialization;
using Microsoft.Win32;

namespace ClipFlow {
    public static class AutostartHelper {
        private const string RUN_KEY = @"Software\Microsoft\Windows\CurrentVersion\Run";
        private const string APP_NAME = "Rewind";
        private static readonly string[] OLD_APP_NAMES = new string[] { "Flashback", "ClipFlow" };

        public static bool IsAutostartEnabled() {
            try {
                using (var key = Registry.CurrentUser.OpenSubKey(RUN_KEY, false)) {
                    if (key != null) {
                        var val = key.GetValue(APP_NAME);
                        if (val != null) return true;
                        // Check legacy names
                        foreach (var old in OLD_APP_NAMES) {
                            var oldVal = key.GetValue(old);
                            if (oldVal != null) return true;
                        }
                    }
                }
            } catch { }
            return false;
        }

        public static bool SetAutostart(bool enable) {
            try {
                using (var key = Registry.CurrentUser.OpenSubKey(RUN_KEY, true)) {
                    if (key != null) {
                        // Remove old legacy entries if present
                        foreach (var old in OLD_APP_NAMES) {
                            try { key.DeleteValue(old, false); } catch { }
                        }

                        if (enable) {
                            string exePath = GetExePath();
                            key.SetValue(APP_NAME, string.Format("\"{0}\" --minimized", exePath));
                        } else {
                            key.DeleteValue(APP_NAME, false);
                        }
                        return true;
                    }
                }
            } catch { }
            return false;
        }

        public static string GetExePath() {
            string exePath = "";
            try {
                exePath = Process.GetCurrentProcess().MainModule.FileName;
            } catch { }
            if (string.IsNullOrEmpty(exePath) || !File.Exists(exePath)) {
                exePath = Assembly.GetExecutingAssembly().Location;
            }
            return exePath;
        }
    }

    public static class ShortcutHelper {
        private static string GetDesktopLinkPath() {
            return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), "Rewind.lnk");
        }

        private static string GetStartMenuRootLinkPath() {
            return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "Rewind.lnk");
        }

        private static string GetStartMenuSubLinkPath() {
            return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "Rewind", "Rewind.lnk");
        }

        public static bool IsDesktopShortcutCreated() {
            try { return File.Exists(GetDesktopLinkPath()); } catch { return false; }
        }

        public static bool IsStartMenuShortcutCreated() {
            try {
                return File.Exists(GetStartMenuRootLinkPath()) || File.Exists(GetStartMenuSubLinkPath());
            } catch { return false; }
        }

        public static bool SetDesktopShortcut(bool enable) {
            try {
                string lnk = GetDesktopLinkPath();
                if (enable) {
                    string exe = AutostartHelper.GetExePath();
                    CreateShortcut(lnk, exe, "Rewind - Replay Buffer & Clipping");
                    SetAppUserModelId(lnk, "Rewind.App");
                    NotifyShell(null);
                } else {
                    if (File.Exists(lnk)) File.Delete(lnk);
                }
                return true;
            } catch {
                return false;
            }
        }

        public static bool SetStartMenuShortcut(bool enable) {
            try {
                string programsPath = Environment.GetFolderPath(Environment.SpecialFolder.Programs);
                string rootLnk = GetStartMenuRootLinkPath();
                string subFolder = Path.Combine(programsPath, "Rewind");
                string subLnk = GetStartMenuSubLinkPath();

                if (enable) {
                    string exe = AutostartHelper.GetExePath();
                    if (!Directory.Exists(programsPath)) Directory.CreateDirectory(programsPath);
                    CreateShortcut(rootLnk, exe, "Rewind - Replay Buffer & Clipping");
                    SetAppUserModelId(rootLnk, "Rewind.App");

                    if (!Directory.Exists(subFolder)) Directory.CreateDirectory(subFolder);
                    CreateShortcut(subLnk, exe, "Rewind - Replay Buffer & Clipping");
                    SetAppUserModelId(subLnk, "Rewind.App");

                    RegisterAppPaths(exe);
                    NotifyShell(programsPath);
                } else {
                    if (File.Exists(rootLnk)) File.Delete(rootLnk);
                    if (Directory.Exists(subFolder)) Directory.Delete(subFolder, true);
                    UnregisterAppPaths();
                    NotifyShell(programsPath);
                }
                return true;
            } catch {
                return false;
            }
        }

        public static void EnsureAppPathsRegistered() {
            try {
                RegisterAppPaths(AutostartHelper.GetExePath());
            } catch { }
        }

        private static void CreateShortcut(string shortcutPath, string targetExePath, string description) {
            Type shellType = Type.GetTypeFromProgID("WScript.Shell");
            dynamic shell = Activator.CreateInstance(shellType);
            var shortcut = shell.CreateShortcut(shortcutPath);
            shortcut.TargetPath = targetExePath;
            shortcut.WorkingDirectory = Path.GetDirectoryName(targetExePath);
            shortcut.Description = description;
            shortcut.IconLocation = targetExePath + ",0";
            shortcut.Save();
        }

        [ComImport, Guid("00021401-0000-0000-C000-000000000046"), ClassInterface(ClassInterfaceType.None)]
        private class ShellLinkClass {}

        [ComImport, Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IPropertyStore {
            void GetCount(out uint cProps);
            void GetAt(uint iProp, out PROPERTYKEY pkey);
            void GetValue(ref PROPERTYKEY key, [Out] PROPVARIANT pv);
            void SetValue(ref PROPERTYKEY key, [In] PROPVARIANT pv);
            void Commit();
        }

        [StructLayout(LayoutKind.Sequential, Pack = 4)]
        private struct PROPERTYKEY {
            public Guid fmtid;
            public uint pid;
            public PROPERTYKEY(Guid g, uint p) { fmtid = g; pid = p; }
        }

        [StructLayout(LayoutKind.Explicit)]
        private class PROPVARIANT : IDisposable {
            [FieldOffset(0)] public ushort vt;
            [FieldOffset(8)] public IntPtr pwszVal;

            public PROPVARIANT(string s) {
                vt = 31;
                pwszVal = Marshal.StringToCoTaskMemUni(s);
            }
            public void Dispose() {
                if (pwszVal != IntPtr.Zero) {
                    Marshal.FreeCoTaskMem(pwszVal);
                    pwszVal = IntPtr.Zero;
                }
            }
        }

        private static readonly PROPERTYKEY PKEY_AppUserModel_ID = new PROPERTYKEY(new Guid("9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3"), 5);

        private static void SetAppUserModelId(string lnkPath, string appId) {
            try {
                var shellLink = new ShellLinkClass();
                var persistFile = (System.Runtime.InteropServices.ComTypes.IPersistFile)shellLink;
                persistFile.Load(lnkPath, 2);
                var store = (IPropertyStore)shellLink;
                PROPERTYKEY key = PKEY_AppUserModel_ID;
                using (var pv = new PROPVARIANT(appId)) {
                    store.SetValue(ref key, pv);
                    store.Commit();
                }
                persistFile.Save(lnkPath, true);
            } catch { }
        }

        [DllImport("shell32.dll")]
        private static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);

        private static void NotifyShell(string folderPath) {
            try {
                SHChangeNotify(0x08000000, 0, IntPtr.Zero, IntPtr.Zero);
                if (!string.IsNullOrEmpty(folderPath)) {
                    IntPtr pPath = Marshal.StringToCoTaskMemUni(folderPath);
                    SHChangeNotify(0x00001000, 0x0005, pPath, IntPtr.Zero);
                    Marshal.FreeCoTaskMem(pPath);
                }
            } catch { }
        }

        private static void RegisterAppPaths(string mainExePath) {
            try {
                using (var key = Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\Windows\CurrentVersion\App Paths\Rewind.exe")) {
                    if (key != null) {
                        key.SetValue("", mainExePath);
                        key.SetValue("Path", Path.GetDirectoryName(mainExePath));
                    }
                }
                using (var key = Registry.CurrentUser.CreateSubKey(@"Software\Classes\Applications\Rewind.exe")) {
                    if (key != null) {
                        key.SetValue("FriendlyAppName", "Rewind");
                        using (var cmd = key.CreateSubKey(@"shell\open\command")) {
                            if (cmd != null) cmd.SetValue("", string.Format("\"{0}\" \"%1\"", mainExePath));
                        }
                    }
                }
            } catch { }
        }

        private static void UnregisterAppPaths() {
            try { Registry.CurrentUser.DeleteSubKeyTree(@"Software\Microsoft\Windows\CurrentVersion\App Paths\Rewind.exe", false); } catch { }
            try { Registry.CurrentUser.DeleteSubKeyTree(@"Software\Classes\Applications\Rewind.exe", false); } catch { }
        }
    }

    public class AppSettings {
        public int ClipDuration { get; set; }
        public int Fps { get; set; }
        public string Bitrate { get; set; }
        public string Hotkey { get; set; }
        public string ClipsFolder { get; set; }
        public bool BufferActive { get; set; }
        public bool PlaySound { get; set; }
        public bool StartMinimized { get; set; }
        public bool AutoStart { get; set; }
        public int SystemVolumePercent { get; set; }
        public int MicVolumePercent { get; set; }
        public string SelectedMicId { get; set; }
        public bool CaptureCursor { get; set; }
        public string Theme { get; set; }
        public string SoundPreset { get; set; }
        public string CustomSoundPath { get; set; }
        public bool ShowNotification { get; set; }
        public string PerformanceProfile { get; set; }
        public string Language { get; set; }
        public int SelectedDisplayIndex { get; set; }
        public string SelectedDisplayDevice { get; set; }
        public bool AdvancedMode { get; set; }
        public bool SeparateAudioTracks { get; set; }
        public bool SecondaryHotkeyEnabled { get; set; }
        public string SecondaryHotkey { get; set; }
        public int SecondaryClipDuration { get; set; }
        public bool StorageLimitEnabled { get; set; }
        public int MaxStorageLimitGB { get; set; }
        public int MaxClipAgeDays { get; set; }
        public string CaptureEngine { get; set; }

        public AppSettings() {
            CaptureEngine = "DirectX";
            Language = "pl";
            AdvancedMode = false;
            SeparateAudioTracks = false;
            SecondaryHotkeyEnabled = true;
            SecondaryHotkey = "F7";
            SecondaryClipDuration = 120;
            StorageLimitEnabled = false;
            MaxStorageLimitGB = 25;
            MaxClipAgeDays = 0;
            SelectedDisplayIndex = 0;
            SelectedDisplayDevice = "";
            ClipDuration = 30;
            Fps = 60;
            Bitrate = "12M";
            Hotkey = "F8";
            BufferActive = true;
            PlaySound = true;
            StartMinimized = false;
            AutoStart = false;
            CaptureCursor = false;
            Theme = "Dark";
            SoundPreset = "Default";
            CustomSoundPath = "";
            ShowNotification = true;
            PerformanceProfile = "Balanced";
            SystemVolumePercent = 100;
            MicVolumePercent = 100;
            SelectedMicId = "default";

            string videosClips = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.MyVideos), "Rewind");
            if (!Directory.Exists(videosClips)) {
                try { Directory.CreateDirectory(videosClips); } catch { }
            }
            ClipsFolder = videosClips;
        }

        private static readonly object _configLock = new object();
        private static string _cachedConfigPath;

        public static string GetConfigPath() {
            lock (_configLock) {
                if (!string.IsNullOrEmpty(_cachedConfigPath)) {
                    return _cachedConfigPath;
                }

                string baseDir = AppDomain.CurrentDomain.BaseDirectory;
                string localConfig = Path.Combine(baseDir, "rewind_settings.json");

                try {
                    string testFile = Path.Combine(baseDir, ".write_test_" + Guid.NewGuid().ToString("N"));
                    File.WriteAllText(testFile, "1");
                    File.Delete(testFile);
                    _cachedConfigPath = localConfig;
                    return _cachedConfigPath;
                } catch {
                    string appDataDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Rewind");
                    if (!Directory.Exists(appDataDir)) {
                        try { Directory.CreateDirectory(appDataDir); } catch { }
                    }
                    _cachedConfigPath = Path.Combine(appDataDir, "rewind_settings.json");
                    return _cachedConfigPath;
                }
            }
        }

        private static string ValidateHotkeyOrDefault(string hotkey, string defaultHotkey) {
            if (string.IsNullOrWhiteSpace(hotkey)) {
                return defaultHotkey;
            }
            uint mod;
            uint vk;
            if (!NativeMethods.ParseHotkey(hotkey, out mod, out vk)) {
                return defaultHotkey;
            }
            return hotkey.Trim();
        }

        public static AppSettings Load() {
            lock (_configLock) {
                string path = GetConfigPath();
                try {
                    // If new config doesn't exist, check legacy config files for smooth upgrade
                    if (!File.Exists(path)) {
                        string baseDir = AppDomain.CurrentDomain.BaseDirectory;
                        string[] oldFiles = new string[] {
                            Path.Combine(baseDir, "flashback_settings.json"),
                            Path.Combine(baseDir, "clipflow_settings.json"),
                            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Flashback", "flashback_settings.json"),
                            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "ClipFlow", "clipflow_settings.json")
                        };
                        foreach (var old in oldFiles) {
                            if (File.Exists(old)) {
                                try { File.Copy(old, path, true); break; } catch { }
                            }
                        }
                    }

                    if (File.Exists(path)) {
                        string json = File.ReadAllText(path, Encoding.UTF8);
                        var serializer = new JavaScriptSerializer();
                        var settings = serializer.Deserialize<AppSettings>(json);
                        if (settings != null) {
                            if (settings.SystemVolumePercent < 0 || settings.SystemVolumePercent > 1000) settings.SystemVolumePercent = 100;
                            if (settings.MicVolumePercent < 0 || settings.MicVolumePercent > 1000) settings.MicVolumePercent = 100;
                            if (string.IsNullOrEmpty(settings.SelectedMicId)) settings.SelectedMicId = "default";
                            if (settings.SelectedDisplayDevice == null) settings.SelectedDisplayDevice = "";
                            if (settings.SelectedDisplayIndex < 0) settings.SelectedDisplayIndex = 0;
                            if (string.IsNullOrEmpty(settings.Theme)) settings.Theme = "Dark";
                            if (string.IsNullOrEmpty(settings.SoundPreset)) settings.SoundPreset = "Default";
                            if (settings.CustomSoundPath == null) settings.CustomSoundPath = "";
                            if (string.IsNullOrEmpty(settings.PerformanceProfile)) settings.PerformanceProfile = "Balanced";
                            if (settings.ClipDuration < 5 || settings.ClipDuration > 600) settings.ClipDuration = 30;
                            if (settings.Fps < 15 || settings.Fps > 360) settings.Fps = 60;
                            if (string.IsNullOrEmpty(settings.Bitrate)) settings.Bitrate = "12M";
                            settings.Hotkey = ValidateHotkeyOrDefault(settings.Hotkey, "F8");
                            settings.SecondaryHotkey = ValidateHotkeyOrDefault(settings.SecondaryHotkey, "F7");
                            if (string.Equals(settings.SecondaryHotkey, settings.Hotkey, StringComparison.OrdinalIgnoreCase)) {
                                settings.SecondaryHotkey = string.Equals(settings.Hotkey, "F7", StringComparison.OrdinalIgnoreCase) ? "F8" : "F7";
                            }
                            if (settings.SecondaryClipDuration < 5 || settings.SecondaryClipDuration > 600) settings.SecondaryClipDuration = 120;
                            if (settings.MaxStorageLimitGB <= 0) settings.MaxStorageLimitGB = 25;
                            if (string.IsNullOrEmpty(settings.Language)) settings.Language = "pl";
                            if (string.IsNullOrEmpty(settings.CaptureEngine)) settings.CaptureEngine = "DirectX";

                            settings.AutoStart = AutostartHelper.IsAutostartEnabled();

                            if (string.IsNullOrWhiteSpace(settings.ClipsFolder)) {
                                settings.ClipsFolder = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.MyVideos), "Rewind");
                            }
                            if (!Directory.Exists(settings.ClipsFolder)) {
                                try { Directory.CreateDirectory(settings.ClipsFolder); } catch { }
                            }
                            return settings;
                        }
                    }
                } catch { }

                var def = new AppSettings();
                def.AutoStart = AutostartHelper.IsAutostartEnabled();
                def.Save();
                return def;
            }
        }

        public void Save() {
            lock (_configLock) {
                string tmpPath = null;
                try {
                    Hotkey = ValidateHotkeyOrDefault(Hotkey, "F8");
                    SecondaryHotkey = ValidateHotkeyOrDefault(SecondaryHotkey, "F7");
                    if (string.Equals(SecondaryHotkey, Hotkey, StringComparison.OrdinalIgnoreCase)) {
                        SecondaryHotkey = string.Equals(Hotkey, "F7", StringComparison.OrdinalIgnoreCase) ? "F8" : "F7";
                    }

                    string path = GetConfigPath();
                    string dir = Path.GetDirectoryName(path);
                    if (!string.IsNullOrEmpty(dir) && !Directory.Exists(dir)) {
                        Directory.CreateDirectory(dir);
                    }

                    var serializer = new JavaScriptSerializer();
                    string json = serializer.Serialize(this);
                    tmpPath = path + ".tmp." + Guid.NewGuid().ToString("N");
                    File.WriteAllText(tmpPath, json, Encoding.UTF8);

                    if (File.Exists(path)) {
                        try {
                            File.Replace(tmpPath, path, null, true);
                        } catch {
                            File.Copy(tmpPath, path, true);
                            try { File.Delete(tmpPath); } catch { }
                        }
                    } else {
                        File.Move(tmpPath, path);
                    }
                } catch {
                    if (!string.IsNullOrEmpty(tmpPath)) {
                        try { if (File.Exists(tmpPath)) File.Delete(tmpPath); } catch { }
                    }
                }
            }
        }
    }
}
