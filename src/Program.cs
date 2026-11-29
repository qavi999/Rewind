using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows;

namespace ClipFlow {
    public static class Program {
        [DllImport("user32.dll")]
        private static extern bool SetForegroundWindow(IntPtr hWnd);

        [DllImport("user32.dll")]
        private static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);

        [DllImport("shell32.dll", SetLastError = true)]
        private static extern void SetCurrentProcessExplicitAppUserModelID([MarshalAs(UnmanagedType.LPWStr)] string AppID);

        private const int SW_RESTORE = 9;
        private static Mutex _singleInstanceMutex;

        [STAThread]
        public static void Main(string[] args) {
            try {
                SetCurrentProcessExplicitAppUserModelID("Rewind.App");
            } catch { }

            try {
                System.Windows.Media.RenderOptions.ProcessRenderMode = System.Windows.Interop.RenderMode.SoftwareOnly;
            } catch { }

            bool isNewInstance = false;
            try {
                _singleInstanceMutex = new Mutex(true, "Global\\Rewind_SingleInstance_App", out isNewInstance);
            } catch {
                // Fallback to session-local mutex if Global namespace is restricted
                try {
                    _singleInstanceMutex = new Mutex(true, "Local\\Rewind_SingleInstance_App", out isNewInstance);
                } catch {
                    isNewInstance = true;
                }
            }

            if (!isNewInstance) {
                try {
                    // Wake up running instance even if hidden in system tray
                    uint msg = NativeMethods.RegisterWindowMessage(NativeMethods.REWIND_SHOW_MESSAGE_NAME);
                    if (msg != 0) {
                        NativeMethods.PostMessage(NativeMethods.HWND_BROADCAST, msg, IntPtr.Zero, IntPtr.Zero);
                    }

                    // Also try bringing any visible window to front as fallback
                    using (Process current = Process.GetCurrentProcess()) {
                        foreach (Process p in Process.GetProcessesByName(current.ProcessName)) {
                            using (p) {
                                if (p.Id != current.Id && p.MainWindowHandle != IntPtr.Zero) {
                                    ShowWindow(p.MainWindowHandle, SW_RESTORE);
                                    SetForegroundWindow(p.MainWindowHandle);
                                    break;
                                }
                            }
                        }
                    }
                } catch { } finally {
                    if (_singleInstanceMutex != null) {
                        try { _singleInstanceMutex.Dispose(); } catch { }
                        _singleInstanceMutex = null;
                    }
                }
                return;
            }

            BufferEngine engine = null;
            try {
                var app = new System.Windows.Application();
                app.ShutdownMode = ShutdownMode.OnExplicitShutdown;

                var settings = AppSettings.Load();
                engine = new BufferEngine(settings);
                var mainWindow = new MainWindow(settings, engine);

                bool startMinimized = settings.StartMinimized;
                bool forceShow = false;
                if (args != null) {
                    for (int i = 0; i < args.Length; i++) {
                        string a = args[i].ToLowerInvariant();
                        if (a == "--minimized" || a == "-minimized" || a == "--autostart" || a == "-silent") {
                            startMinimized = true;
                        } else if (a == "--show" || a == "-show" || a == "--settings" || a == "-open") {
                            forceShow = true;
                            startMinimized = false;
                        }
                    }
                }

                if (forceShow) {
                    startMinimized = false;
                }

                mainWindow.InitializeSystemIntegration(startMinimized);

                app.Run();
            } catch (Exception ex) {
                System.Windows.MessageBox.Show(
                    "Wystąpił błąd podczas działania aplikacji Rewind:\n\n" + ex.Message,
                    "Rewind Błąd",
                    MessageBoxButton.OK,
                    MessageBoxImage.Error
                );
            } finally {
                if (engine != null) {
                    try { engine.Dispose(); } catch { }
                }
                if (_singleInstanceMutex != null) {
                    if (isNewInstance) {
                        try { _singleInstanceMutex.ReleaseMutex(); } catch { }
                    }
                    try { _singleInstanceMutex.Dispose(); } catch { }
                    _singleInstanceMutex = null;
                }
            }
        }
    }
}
