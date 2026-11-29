using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Data;
using System.Windows.Forms;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Shell;
using Application = System.Windows.Application;
using Binding = System.Windows.Data.Binding;
using Brush = System.Windows.Media.Brush;
using Brushes = System.Windows.Media.Brushes;
using Button = System.Windows.Controls.Button;
using Color = System.Windows.Media.Color;
using FontFamily = System.Windows.Media.FontFamily;
using HorizontalAlignment = System.Windows.HorizontalAlignment;
using KeyEventArgs = System.Windows.Input.KeyEventArgs;
using MessageBox = System.Windows.MessageBox;
using Orientation = System.Windows.Controls.Orientation;
using Slider = System.Windows.Controls.Slider;
using TextBox = System.Windows.Controls.TextBox;

namespace ClipFlow {
    // -------------------------------------------------------------------------
    // NON-INTRUSIVE HUD TOAST NOTIFICATION WINDOW (WS_EX_NOACTIVATE)
    // -------------------------------------------------------------------------
    public class HudNotificationWindow : Window {
        private static HudNotificationWindow _currentInstance;
        private System.Windows.Threading.DispatcherTimer _timer;

        public static void ShowToast(string fileName, int duration, string clipPath, ThemePalette theme, UiStrings strings = null) {
            try {
                if (_currentInstance != null) {
                    try { _currentInstance.Close(); } catch { }
                    _currentInstance = null;
                }

                var hud = new HudNotificationWindow(fileName, duration, clipPath, theme, strings);
                _currentInstance = hud;
                hud.Show();
            } catch { }
        }

        public HudNotificationWindow(string fileName, int duration, string clipPath, ThemePalette theme, UiStrings strings = null) {
            WindowStyle = WindowStyle.None;
            AllowsTransparency = true;
            Topmost = true;
            ShowInTaskbar = false;
            ResizeMode = ResizeMode.NoResize;
            Width = 344;
            Height = 66;
            Background = Brushes.Transparent;
            FontFamily = new FontFamily("Segoe UI Variable Text, Segoe UI, sans-serif");

            Left = SystemParameters.WorkArea.Right - 362;
            Top = SystemParameters.WorkArea.Bottom - 84;

            ThemePalette t = theme ?? ThemePalette.Dark();

            var outer = new Border {
                CornerRadius = new CornerRadius(8),
                Background = t.CardBg,
                BorderBrush = t.CardBorder,
                BorderThickness = new Thickness(1),
                Padding = new Thickness(12, 10, 12, 10)
            };

            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(34) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            var iconBox = new Border {
                Width = 32,
                Height = 32,
                CornerRadius = new CornerRadius(6),
                Background = t.StatusBadgeBg,
                BorderBrush = t.StatusBadgeBorder,
                BorderThickness = new Thickness(1),
                VerticalAlignment = VerticalAlignment.Center,
                Child = Icons.Create(Icons.Check, t.StatusLiveDot, 15, 2.2)
            };
            Grid.SetColumn(iconBox, 0);
            grid.Children.Add(iconBox);

            var textStack = new StackPanel {
                Orientation = Orientation.Vertical,
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(10, 0, 10, 0)
            };

            string titleFormat = strings != null ? MainWindow.CleanText(strings.HudTitleFormat) : "Replay saved ({0}s)";
            string openText = strings != null ? MainWindow.CleanText(strings.HudOpenBtn) : "Open";

            textStack.Children.Add(new TextBlock {
                Text = string.Format(titleFormat, duration),
                FontSize = 12.5,
                FontWeight = FontWeights.SemiBold,
                Foreground = t.TextPrimary
            });

            textStack.Children.Add(new TextBlock {
                Text = fileName,
                FontSize = 11,
                Foreground = t.TextSecondary,
                TextTrimming = TextTrimming.CharacterEllipsis,
                Margin = new Thickness(0, 2, 0, 0)
            });

            Grid.SetColumn(textStack, 1);
            grid.Children.Add(textStack);

            var openBtn = new Button {
                Content = openText,
                Cursor = System.Windows.Input.Cursors.Hand,
                FontSize = 11,
                FontWeight = FontWeights.SemiBold,
                Padding = new Thickness(10, 5, 10, 5),
                Background = t.ButtonBg,
                BorderBrush = t.ButtonBorder,
                BorderThickness = new Thickness(1),
                Foreground = t.TextPrimary,
                VerticalAlignment = VerticalAlignment.Center
            };
            MainWindow.StyleModernButton(openBtn, 6);
            openBtn.MouseEnter += delegate { openBtn.Background = t.ButtonHoverBg; };
            openBtn.MouseLeave += delegate { openBtn.Background = t.ButtonBg; };
            openBtn.Click += delegate {
                try {
                    Process.Start("explorer.exe", string.Format("/select,\"{0}\"", clipPath));
                } catch { }
                Close();
            };
            Grid.SetColumn(openBtn, 2);
            grid.Children.Add(openBtn);

            outer.Child = grid;
            outer.MouseLeftButtonDown += delegate {
                try {
                    Process.Start("explorer.exe", string.Format("/select,\"{0}\"", clipPath));
                } catch { }
                Close();
            };

            Content = outer;

            _timer = new System.Windows.Threading.DispatcherTimer {
                Interval = TimeSpan.FromSeconds(3.5)
            };
            _timer.Tick += delegate {
                _timer.Stop();
                Close();
            };
            _timer.Start();
        }

        protected override void OnSourceInitialized(EventArgs e) {
            base.OnSourceInitialized(e);
            var hwnd = new WindowInteropHelper(this).Handle;
            int exStyle = NativeMethods.GetWindowLong(hwnd, NativeMethods.GWL_EXSTYLE);
            NativeMethods.SetWindowLong(hwnd, NativeMethods.GWL_EXSTYLE, exStyle | NativeMethods.WS_EX_NOACTIVATE | NativeMethods.WS_EX_TOOLWINDOW | NativeMethods.WS_EX_TOPMOST);
        }
    }

    // -------------------------------------------------------------------------
    // MAIN REWIND WINDOW (TOP-BAR STUDIO WORKSPACE + 2-COLUMN INSPECTOR)
    // -------------------------------------------------------------------------
    public class MainWindow : Window {
        private readonly AppSettings _settings;
        private readonly BufferEngine _engine;
        private NotifyIcon _notifyIcon;
        private ToolStripMenuItem _trayBufferToggleItem;
        private ToolStripMenuItem _trayStatusItem;
        private bool _isExiting;
        private IntPtr _hwnd;
        private HwndSource _hwndSource;
        private static readonly uint WM_SHOWME = NativeMethods.RegisterWindowMessage(NativeMethods.REWIND_SHOW_MESSAGE_NAME);

        // Left Sidebar Navigation (5 Workspaces)
        private int _activeCategoryIndex = 0;
        private List<Button> _sidebarNavButtons = new List<Button>();

        // Sidebar Capture Dock & Footer Indicators
        private Border _headerStatusPill;
        private System.Windows.Shapes.Ellipse _headerStatusDot;
        private TextBlock _headerStatusText;
        private TextBlock _headerEncoderText;
        private TextBlock _footerEngineText;

        // Workspaces
        private Grid _contentArea;
        private Grid _viewClips;
        private ScrollViewer _viewVideo;
        private ScrollViewer _viewAudio;
        private ScrollViewer _viewHotkeys;
        private ScrollViewer _viewSystem;

        // Unified Capture Dock (Left Sidebar) & Telemetry Tiles (Inspector)
        private Border _deckStatusPill;
        private System.Windows.Shapes.Ellipse _deckStatusDot;
        private TextBlock _deckStatusText;
        private TextBlock _deckStatusSubText;
        private Button _saveReplayBtn;
        private TextBlock _saveReplayBtnText;
        private Button _saveLongBtn;
        private TextBlock _saveLongBtnText;
        private Button _deckToggleBufferBtn;
        private TextBlock _deckToggleBufferText;
        private UIElement _deckToggleBufferIcon;
        private TextBlock _statDurVal;
        private TextBlock _statFpsVal;
        private TextBlock _statBitVal;
        private TextBlock _statEngineVal;
        private bool _isSavingClip;

        // Inspector Card (Selected Clip Preview vs Folder Summary)
        private Border _inspectorThumbBox;
        private System.Windows.Controls.Image _inspectorThumbImg;
        private TextBlock _inspectorTitle;
        private TextBlock _inspectorMeta;
        private StackPanel _inspectorClipActions;
        private TextBlock _inspectorFolderPath;
        private Button _inspectorOpenFolderBtn;
        private string _selectedClipPath;
        private List<Border> _clipRowBorders = new List<Border>();

        // Async Thumbnail Cache & Queue
        private class ThumbRequest {
            public string ClipPath;
            public string CachePath;
            public System.Windows.Controls.Image TargetImage;
            public UIElement FallbackIcon;
            public int Generation;
        }
        private readonly object _thumbQueueLock = new object();
        private readonly Queue<ThumbRequest> _thumbQueue = new Queue<ThumbRequest>();
        private int _activeThumbWorkers = 0;
        private int _clipsRenderGeneration = 0;
        private static string _thumbCacheDir;

        // Inline Toast & Search
        private Border _toastBanner;
        private Border _toastIconHost;
        private TextBlock _toastText;
        private Button _toastOpenBtn;
        private string _lastSavedClipPath;

        private TextBox _clipsSearchBox;
        private TextBlock _clipsSearchPlaceholder;
        private Button _clipsSearchClearBtn;
        private string _clipsSearchQuery = "";
        private TextBlock _clipsStatsText;
        private StackPanel _clipsListPanel;
        private TextBlock _emptyNotice;

        // Video Settings Controls
        private TextBlock _screenDropdownText;
        private Border _durationContainer;
        private Border _fpsContainer;
        private Border _bitrateContainer;
        private StackPanel _durationPillsStack;
        private StackPanel _fpsPillsStack;
        private StackPanel _bitratePillsStack;
        private List<Button> _durationButtons = new List<Button>();
        private List<Button> _fpsButtons = new List<Button>();
        private List<Button> _bitrateButtons = new List<Button>();
        private StackPanel _enginePillsStack;
        private List<Button> _engineButtons = new List<Button>();
        private TextBlock _folderPathText;
        private TextBlock _videoGpuBadgeText;

        // Audio & Hotkeys Controls
        private TextBlock _micDropdownText;
        private TextBlock _sysVolLabel;
        private TextBlock _micVolLabel;
        private Slider _sysVolSlider;
        private Slider _micVolSlider;
        private Border _sysVolContainer;
        private Border _micVolContainer;
        private StackPanel _sysVolBox;
        private StackPanel _micVolBox;
        private bool _isUpdatingAudioSliders;
        private List<Button> _soundPresetButtons = new List<Button>();
        private TextBlock _customSoundPathText;

        private Border _hotkeyContainer;
        private StackPanel _hotkeyPillsStack;
        private List<Button> _hotkeyButtons = new List<Button>();
        private Border _secHotkeyContainer;
        private StackPanel _secHotkeyPillsStack;
        private List<Button> _secHotkeyButtons = new List<Button>();
        private Border _secDurationContainer;
        private StackPanel _secDurationPillsStack;
        private List<Button> _secDurationButtons = new List<Button>();

        // System & About Controls
        private TextBlock _langDropdownText;
        private List<Button> _themeButtons = new List<Button>();
        private Button _toggleBufferBtn;
        private TextBlock _aboutGpuText;
        private TextBlock _aboutAudioText;

        private ThemePalette _theme;
        private UiStrings _L;

        public MainWindow(AppSettings settings, BufferEngine engine) {
            _settings = settings;
            _engine = engine;
            _L = AppLocalization.Get(_settings.Language);
            _theme = (_settings.Theme == "Light") ? ThemePalette.Light() : ThemePalette.Dark();
            SoundEffect.Configure(_settings);

            ApplyModernThemeResources(_theme.IsDark);
            InitWindow();
            BuildLayout();
            InitTrayIcon();
            HookEngineEvents();

            Closing += OnWindowClosing;
            KeyDown += OnWindowKeyDown;
        }

        public void SwitchLanguage(string langCode) {
            _settings.Language = langCode;
            _settings.Save();
            _L = AppLocalization.Get(langCode);

            BuildLayout();
            SwitchCategory(_activeCategoryIndex, false);
            InitTrayIcon();
            SyncDynamicState();
            RefreshClipsList();
        }

        public void ApplyTheme(bool isDark) {
            _settings.Theme = isDark ? "Dark" : "Light";
            _settings.Save();
            _theme = isDark ? ThemePalette.Dark() : ThemePalette.Light();
            Background = _theme.WindowBg;
            Foreground = _theme.TextPrimary;
            if (_hwnd != IntPtr.Zero) {
                NativeMethods.ApplyModernDwmAttributes(_hwnd, isDark);
            }
            ApplyModernThemeResources(isDark);
            BuildLayout();
            SwitchCategory(_activeCategoryIndex, false);
            SyncDynamicState();
            RefreshClipsList();
        }

        private void ApplyModernThemeResources(bool isDark) {
            try {
                string thumbColor = isDark ? "#2C303D" : "#C4C9D4";
                string hoverColor = isDark ? "#3E4456" : "#9AA2B4";
                string dragColor = isDark ? "#163A7A" : "#163A7A";
                string sliderTrack = isDark ? "#1E212B" : "#D4D8E2";
                string sliderFill = isDark ? "#163A7A" : "#163A7A";
                string sliderThumb = "#FFFFFF";
                string sliderThumbBorder = isDark ? "#2D60BD" : "#163A7A";

                string xaml = string.Format(@"
<ResourceDictionary xmlns=""http://schemas.microsoft.com/winfx/2006/xaml/presentation""
                    xmlns:x=""http://schemas.microsoft.com/winfx/2006/xaml"">

    <ControlTemplate x:Key=""VerticalScrollBarTemplate"" TargetType=""{{x:Type ScrollBar}}"">
        <Grid x:Name=""Bg"" Background=""Transparent"" SnapsToDevicePixels=""true"">
            <Track x:Name=""PART_Track"" IsDirectionReversed=""true"" HorizontalAlignment=""Center"">
                <Track.DecreaseRepeatButton>
                    <RepeatButton Command=""{{x:Static ScrollBar.PageUpCommand}}"" Focusable=""false"" Opacity=""0"">
                        <RepeatButton.Template>
                            <ControlTemplate TargetType=""{{x:Type RepeatButton}}""><Rectangle Fill=""Transparent""/></ControlTemplate>
                        </RepeatButton.Template>
                    </RepeatButton>
                </Track.DecreaseRepeatButton>
                <Track.IncreaseRepeatButton>
                    <RepeatButton Command=""{{x:Static ScrollBar.PageDownCommand}}"" Focusable=""false"" Opacity=""0"">
                        <RepeatButton.Template>
                            <ControlTemplate TargetType=""{{x:Type RepeatButton}}""><Rectangle Fill=""Transparent""/></ControlTemplate>
                        </RepeatButton.Template>
                    </RepeatButton>
                </Track.IncreaseRepeatButton>
                <Track.Thumb>
                    <Thumb>
                        <Thumb.Template>
                            <ControlTemplate TargetType=""{{x:Type Thumb}}"">
                                <Border x:Name=""thumbBorder"" Width=""5"" CornerRadius=""2.5"" Margin=""1,2,1,2"" Opacity=""0.7"" Background=""{0}""/>
                                <ControlTemplate.Triggers>
                                    <Trigger Property=""IsMouseOver"" Value=""true"">
                                        <Setter TargetName=""thumbBorder"" Property=""Opacity"" Value=""1.0""/>
                                        <Setter TargetName=""thumbBorder"" Property=""Background"" Value=""{1}""/>
                                    </Trigger>
                                    <Trigger Property=""IsDragging"" Value=""true"">
                                        <Setter TargetName=""thumbBorder"" Property=""Opacity"" Value=""1.0""/>
                                        <Setter TargetName=""thumbBorder"" Property=""Background"" Value=""{2}""/>
                                    </Trigger>
                                </ControlTemplate.Triggers>
                            </ControlTemplate>
                        </Thumb.Template>
                    </Thumb>
                </Track.Thumb>
            </Track>
        </Grid>
    </ControlTemplate>

    <ControlTemplate x:Key=""HorizontalScrollBarTemplate"" TargetType=""{{x:Type ScrollBar}}"">
        <Grid x:Name=""Bg"" Background=""Transparent"" SnapsToDevicePixels=""true"">
            <Track x:Name=""PART_Track"" IsDirectionReversed=""false"" VerticalAlignment=""Center"">
                <Track.DecreaseRepeatButton>
                    <RepeatButton Command=""{{x:Static ScrollBar.PageLeftCommand}}"" Focusable=""false"" Opacity=""0"">
                        <RepeatButton.Template>
                            <ControlTemplate TargetType=""{{x:Type RepeatButton}}""><Rectangle Fill=""Transparent""/></ControlTemplate>
                        </RepeatButton.Template>
                    </RepeatButton>
                </Track.DecreaseRepeatButton>
                <Track.IncreaseRepeatButton>
                    <RepeatButton Command=""{{x:Static ScrollBar.PageRightCommand}}"" Focusable=""false"" Opacity=""0"">
                        <RepeatButton.Template>
                            <ControlTemplate TargetType=""{{x:Type RepeatButton}}""><Rectangle Fill=""Transparent""/></ControlTemplate>
                        </RepeatButton.Template>
                    </RepeatButton>
                </Track.IncreaseRepeatButton>
                <Track.Thumb>
                    <Thumb>
                        <Thumb.Template>
                            <ControlTemplate TargetType=""{{x:Type Thumb}}"">
                                <Border x:Name=""thumbBorder"" Height=""5"" CornerRadius=""2.5"" Margin=""2,1,2,1"" Opacity=""0.7"" Background=""{0}""/>
                                <ControlTemplate.Triggers>
                                    <Trigger Property=""IsMouseOver"" Value=""true"">
                                        <Setter TargetName=""thumbBorder"" Property=""Opacity"" Value=""1.0""/>
                                        <Setter TargetName=""thumbBorder"" Property=""Background"" Value=""{1}""/>
                                    </Trigger>
                                    <Trigger Property=""IsDragging"" Value=""true"">
                                        <Setter TargetName=""thumbBorder"" Property=""Opacity"" Value=""1.0""/>
                                        <Setter TargetName=""thumbBorder"" Property=""Background"" Value=""{2}""/>
                                    </Trigger>
                                </ControlTemplate.Triggers>
                            </ControlTemplate>
                        </Thumb.Template>
                    </Thumb>
                </Track.Thumb>
            </Track>
        </Grid>
    </ControlTemplate>

    <Style TargetType=""{{x:Type ScrollBar}}"">
        <Setter Property=""Stylus.IsPressAndHoldEnabled"" Value=""false""/>
        <Setter Property=""Stylus.IsFlicksEnabled"" Value=""false""/>
        <Setter Property=""Background"" Value=""Transparent""/>
        <Style.Triggers>
            <Trigger Property=""Orientation"" Value=""Vertical"">
                <Setter Property=""Width"" Value=""7""/>
                <Setter Property=""MinWidth"" Value=""7""/>
                <Setter Property=""Height"" Value=""Auto""/>
                <Setter Property=""Template"" Value=""{{StaticResource VerticalScrollBarTemplate}}""/>
            </Trigger>
            <Trigger Property=""Orientation"" Value=""Horizontal"">
                <Setter Property=""Width"" Value=""Auto""/>
                <Setter Property=""Height"" Value=""7""/>
                <Setter Property=""MinHeight"" Value=""7""/>
                <Setter Property=""Template"" Value=""{{StaticResource HorizontalScrollBarTemplate}}""/>
            </Trigger>
        </Style.Triggers>
    </Style>

    <Style TargetType=""{{x:Type Slider}}"">
        <Setter Property=""Stylus.IsPressAndHoldEnabled"" Value=""false""/>
        <Setter Property=""Background"" Value=""Transparent""/>
        <Setter Property=""Template"">
            <Setter.Value>
                <ControlTemplate TargetType=""{{x:Type Slider}}"">
                    <Grid VerticalAlignment=""Center"" Height=""20"">
                        <Border Height=""4"" CornerRadius=""2"" Background=""{3}"" VerticalAlignment=""Center""/>
                        <Track x:Name=""PART_Track"">
                            <Track.DecreaseRepeatButton>
                                <RepeatButton Command=""Slider.DecreaseLarge"" Focusable=""false"">
                                    <RepeatButton.Template>
                                        <ControlTemplate TargetType=""{{x:Type RepeatButton}}"">
                                            <Border Height=""4"" CornerRadius=""2"" Background=""{4}"" VerticalAlignment=""Center""/>
                                        </ControlTemplate>
                                    </RepeatButton.Template>
                                </RepeatButton>
                            </Track.DecreaseRepeatButton>
                            <Track.IncreaseRepeatButton>
                                <RepeatButton Command=""Slider.IncreaseLarge"" Focusable=""false"">
                                    <RepeatButton.Template>
                                        <ControlTemplate TargetType=""{{x:Type RepeatButton}}"">
                                            <Border Height=""4"" Background=""Transparent""/>
                                        </ControlTemplate>
                                    </RepeatButton.Template>
                                </RepeatButton>
                            </Track.IncreaseRepeatButton>
                            <Track.Thumb>
                                <Thumb>
                                    <Thumb.Template>
                                        <ControlTemplate TargetType=""{{x:Type Thumb}}"">
                                            <Ellipse Width=""13"" Height=""13"" Fill=""{5}"" Stroke=""{6}"" StrokeThickness=""1.5""/>
                                        </ControlTemplate>
                                    </Thumb.Template>
                                </Thumb>
                            </Track.Thumb>
                        </Track>
                    </Grid>
                </ControlTemplate>
            </Setter.Value>
        </Setter>
    </Style>

</ResourceDictionary>", thumbColor, hoverColor, dragColor, sliderTrack, sliderFill, sliderThumb, sliderThumbBorder);

                var rd = (ResourceDictionary)XamlReader.Parse(xaml);
                this.Resources.MergedDictionaries.Clear();
                this.Resources.MergedDictionaries.Add(rd);
            } catch { }
        }

        public static void StyleModernButton(Button btn, double cornerRadius) {
            var template = new ControlTemplate(typeof(Button));
            var borderFef = new FrameworkElementFactory(typeof(Border));
            borderFef.Name = "border";
            borderFef.SetValue(Border.CornerRadiusProperty, new CornerRadius(cornerRadius));
            borderFef.SetBinding(Border.BackgroundProperty, new Binding("Background") { RelativeSource = new RelativeSource(RelativeSourceMode.TemplatedParent) });
            borderFef.SetBinding(Border.BorderBrushProperty, new Binding("BorderBrush") { RelativeSource = new RelativeSource(RelativeSourceMode.TemplatedParent) });
            borderFef.SetBinding(Border.BorderThicknessProperty, new Binding("BorderThickness") { RelativeSource = new RelativeSource(RelativeSourceMode.TemplatedParent) });
            borderFef.SetBinding(Border.PaddingProperty, new Binding("Padding") { RelativeSource = new RelativeSource(RelativeSourceMode.TemplatedParent) });

            var cpFef = new FrameworkElementFactory(typeof(ContentPresenter));
            cpFef.SetBinding(ContentPresenter.HorizontalAlignmentProperty, new Binding("HorizontalContentAlignment") { RelativeSource = new RelativeSource(RelativeSourceMode.TemplatedParent) });
            cpFef.SetBinding(ContentPresenter.VerticalAlignmentProperty, new Binding("VerticalContentAlignment") { RelativeSource = new RelativeSource(RelativeSourceMode.TemplatedParent) });
            borderFef.AppendChild(cpFef);
            template.VisualTree = borderFef;
            btn.Template = template;
        }

        private void InitWindow() {
            Title = "Rewind";
            Width = 1040;
            Height = 660;
            MinWidth = 900;
            MinHeight = 580;
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            Background = _theme.WindowBg;
            Foreground = _theme.TextPrimary;
            FontFamily = new FontFamily("Segoe UI Variable Text, Segoe UI, sans-serif");
            UseLayoutRounding = true;

            var chrome = new WindowChrome {
                CaptionHeight = 42,
                CornerRadius = new CornerRadius(10),
                GlassFrameThickness = new Thickness(0),
                ResizeBorderThickness = new Thickness(6),
                UseAeroCaptionButtons = false
            };
            WindowChrome.SetWindowChrome(this, chrome);

            var iconImg = LoadAppIconImage();
            if (iconImg != null) {
                Icon = iconImg;
            }
        }

        private static System.Drawing.Icon LoadAppIcon() {
            try {
                var asm = Assembly.GetExecutingAssembly();
                using (var stream = asm.GetManifestResourceStream("app.ico")) {
                    if (stream != null) {
                        return new System.Drawing.Icon(stream, 32, 32);
                    }
                }
            } catch { }

            try {
                string exePath = Process.GetCurrentProcess().MainModule.FileName;
                var ico = System.Drawing.Icon.ExtractAssociatedIcon(exePath);
                if (ico != null) return ico;
            } catch { }

            return SystemIcons.Application;
        }

        public static ImageSource LoadAppIconImage() {
            try {
                var asm = Assembly.GetExecutingAssembly();
                using (var stream = asm.GetManifestResourceStream("app.ico")) {
                    if (stream != null) {
                        var ms = new MemoryStream();
                        byte[] buf = new byte[8192];
                        int r;
                        while ((r = stream.Read(buf, 0, buf.Length)) > 0) {
                            ms.Write(buf, 0, r);
                        }
                        ms.Position = 0;
                        var decoder = new IconBitmapDecoder(ms, BitmapCreateOptions.None, BitmapCacheOption.OnLoad);
                        BitmapFrame bestFrame = null;
                        foreach (var frame in decoder.Frames) {
                            if (bestFrame == null || frame.PixelWidth > bestFrame.PixelWidth) {
                                bestFrame = frame;
                            }
                        }
                        if (bestFrame != null) return bestFrame;
                        if (decoder.Frames.Count > 0) {
                            return decoder.Frames[0];
                        }
                    }
                }
            } catch { }
            return null;
        }

        // ---------------------------------------------------------------------
        // TEXT, ENCODER & AUDIO HELPERS
        // ---------------------------------------------------------------------
        public static string CleanText(string text) {
            if (string.IsNullOrEmpty(text)) return "";
            var sb = new StringBuilder(text.Length);
            for (int i = 0; i < text.Length; i++) {
                char c = text[i];
                if (char.IsSurrogate(c)) continue;
                if (c == '\uFE0F' || c == '\u200D' || c == '\u20E3') continue;
                if ((c >= '\u2100' && c <= '\u27BF') || (c >= '\u25A0' && c <= '\u25FF')) continue;
                sb.Append(c);
            }
            string cleaned = sb.ToString().Trim();
            while (cleaned.Contains("  ")) {
                cleaned = cleaned.Replace("  ", " ");
            }
            return cleaned;
        }

        private static string CleanStatusText(string text) {
            return CleanText(text).Replace("(NVENC)", "").Trim();
        }

        private string GetEncoderShortName() {
            if (_engine != null && !string.IsNullOrEmpty(_engine.ActiveEncoderDisplay)) {
                string disp = _engine.ActiveEncoderDisplay;
                if (disp.IndexOf("NVENC", StringComparison.OrdinalIgnoreCase) >= 0) return "NVENC";
                if (disp.IndexOf("AMF", StringComparison.OrdinalIgnoreCase) >= 0) return "AMF";
                if (disp.IndexOf("QSV", StringComparison.OrdinalIgnoreCase) >= 0) return "QSV";
                if (disp.IndexOf("x264", StringComparison.OrdinalIgnoreCase) >= 0) return "x264";
            }
            string enc = (_engine != null && !string.IsNullOrEmpty(_engine.ActiveEncoder)) ? _engine.ActiveEncoder : "h264_nvenc";
            if (enc == "h264_nvenc") return "NVENC";
            if (enc == "h264_amf") return "AMF";
            if (enc == "h264_qsv") return "QSV";
            if (enc == "libx264") return "x264";
            return enc.Replace("h264_", "").ToUpperInvariant();
        }

        private string GetEncoderDisplayName() {
            if (_engine != null && !string.IsNullOrEmpty(_engine.ActiveEncoderDisplay)) {
                return _engine.ActiveEncoderDisplay;
            }
            string enc = (_engine != null && !string.IsNullOrEmpty(_engine.ActiveEncoder)) ? _engine.ActiveEncoder : "h264_nvenc";
            if (enc == "h264_nvenc") return "NVIDIA NVENC";
            if (enc == "h264_amf") return "AMD AMF";
            if (enc == "h264_qsv") return "Intel QSV";
            if (enc == "libx264") return "CPU x264";
            return enc;
        }

        private string GetAudioSampleRateLabel() {
            int hz = (_engine != null && _engine.ActiveAudioSampleRate > 0) ? _engine.ActiveAudioSampleRate : 48000;
            return string.Format(System.Globalization.CultureInfo.InvariantCulture, "{0:0.#}kHz", hz / 1000.0);
        }

        private string GetCaptureModeLabel() {
            if (_engine != null && !string.IsNullOrEmpty(_engine.ActiveCaptureMode)) {
                return _engine.ActiveCaptureMode;
            }
            return (_settings.CaptureEngine == "GDI") ? CleanText(_L.VideoEngineGdi) : CleanText(_L.VideoEngineDda);
        }

        private string LText(string pl, string en, string de, string es, string fr, string ua) {
            string lang = (_settings != null && !string.IsNullOrEmpty(_settings.Language))
                ? _settings.Language.ToLowerInvariant()
                : "pl";
            if (lang == "en") return en;
            if (lang == "de") return de;
            if (lang == "es") return es;
            if (lang == "fr") return fr;
            if (lang == "ua") return ua;
            return pl;
        }

        // ---------------------------------------------------------------------
        // SHELL LAYOUT: SLIM TOP BAR + LEFT SIDEBAR NAV + WORKSPACE + FOOTER
        // ---------------------------------------------------------------------
        private void BuildLayout() {
            var rootGrid = new Grid();
            rootGrid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(42) }); // Slim Window Header
            rootGrid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) }); // Sidebar + Workspace
            rootGrid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(26) }); // Bottom Telemetry Bar

            var outerBorder = new Border {
                BorderBrush = _theme.WindowBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(10),
                ClipToBounds = true,
                Background = _theme.WindowBg,
                Child = rootGrid
            };
            Content = outerBorder;

            var topBar = CreateTopBar();
            Grid.SetRow(topBar, 0);
            rootGrid.Children.Add(topBar);

            var bodyGrid = new Grid();
            bodyGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(216) }); // Left Category & Capture Rail
            bodyGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) }); // Active Workspace

            var leftSidebar = CreateLeftSidebar();
            Grid.SetColumn(leftSidebar, 0);
            bodyGrid.Children.Add(leftSidebar);

            _contentArea = new Grid {
                Background = _theme.ContentBg,
                ClipToBounds = true
            };

            _viewClips = CreateClipsWorkspace();
            _viewVideo = CreateVideoWorkspace();
            _viewAudio = CreateAudioWorkspace();
            _viewHotkeys = CreateHotkeysWorkspace();
            _viewSystem = CreateSystemWorkspace();

            _viewVideo.Visibility = Visibility.Collapsed;
            _viewAudio.Visibility = Visibility.Collapsed;
            _viewHotkeys.Visibility = Visibility.Collapsed;
            _viewSystem.Visibility = Visibility.Collapsed;

            _contentArea.Children.Add(_viewClips);
            _contentArea.Children.Add(_viewVideo);
            _contentArea.Children.Add(_viewAudio);
            _contentArea.Children.Add(_viewHotkeys);
            _contentArea.Children.Add(_viewSystem);

            Grid.SetColumn(_contentArea, 1);
            bodyGrid.Children.Add(_contentArea);

            Grid.SetRow(bodyGrid, 1);
            rootGrid.Children.Add(bodyGrid);

            var footerBar = CreateFooterBar();
            Grid.SetRow(footerBar, 2);
            rootGrid.Children.Add(footerBar);

            UpdateCaptureBarInfo();
            UpdateRecordingStatusVisuals(_engine != null && _engine.IsRecording);
        }

        private class SidebarNavTag {
            public Border AccentBar;
            public UIElement Icon;
            public TextBlock Label;
            public bool IsActive;
        }

        private FrameworkElement CreateTopBar() {
            var headerBorder = new Border {
                Background = _theme.SidebarBg,
                BorderBrush = _theme.SidebarBorder,
                BorderThickness = new Thickness(0, 0, 0, 1)
            };

            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto }); // Brand
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) }); // Drag spacer
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto }); // Theme + Window buttons

            // 1. Brand + Version Pill
            var brandStack = new StackPanel {
                Orientation = Orientation.Horizontal,
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(14, 0, 12, 0)
            };

            var appIconImg = LoadAppIconImage();
            var logoBox = new Border {
                Width = 22,
                Height = 22,
                CornerRadius = new CornerRadius(5),
                ClipToBounds = true,
                Margin = new Thickness(0, 0, 9, 0),
                Child = appIconImg != null
                    ? (UIElement)new System.Windows.Controls.Image { Source = appIconImg, Stretch = System.Windows.Media.Stretch.Uniform }
                    : Icons.Create(Icons.BrandRewind, _theme.AccentRec, 14, 2.0)
            };
            RenderOptions.SetBitmapScalingMode(logoBox, BitmapScalingMode.HighQuality);
            brandStack.Children.Add(logoBox);

            brandStack.Children.Add(new TextBlock {
                Text = "Rewind",
                FontWeight = FontWeights.SemiBold,
                FontSize = 13.5,
                Foreground = _theme.TextPrimary,
                VerticalAlignment = VerticalAlignment.Center
            });

            var verBadge = new Border {
                Background = _theme.PillUnselectedBg,
                BorderBrush = _theme.PillUnselectedBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(4),
                Padding = new Thickness(5, 1, 5, 1),
                Margin = new Thickness(8, 0, 0, 0),
                VerticalAlignment = VerticalAlignment.Center
            };
            verBadge.Child = new TextBlock {
                Text = "v0.2",
                FontSize = 10,
                FontWeight = FontWeights.SemiBold,
                Foreground = _theme.TextMuted
            };
            brandStack.Children.Add(verBadge);

            Grid.SetColumn(brandStack, 0);
            grid.Children.Add(brandStack);

            // 2. Right Controls: Quick Theme + Minimize + Close
            var rightStack = new StackPanel {
                Orientation = Orientation.Horizontal,
                VerticalAlignment = VerticalAlignment.Stretch
            };

            var themeQuickBtn = CreateWindowHeaderButton(
                _theme.IsDark ? Icons.Sun : Icons.Moon,
                _theme.IsDark ? CleanText(_L.TooltipLightMode) : CleanText(_L.TooltipDarkMode),
                false,
                13.5
            );
            themeQuickBtn.Click += delegate { ApplyTheme(!_theme.IsDark); };
            rightStack.Children.Add(themeQuickBtn);

            var minBtn = CreateWindowHeaderButton(Icons.Minimize, CleanText(_L.TooltipMinimize), false, 11);
            minBtn.Click += delegate {
                WindowState = WindowState.Minimized;
                Hide();
            };
            rightStack.Children.Add(minBtn);

            var closeBtn = CreateWindowHeaderButton(Icons.Close, CleanText(_L.TooltipClose), true, 11);
            closeBtn.Click += delegate {
                Hide();
            };
            rightStack.Children.Add(closeBtn);

            Grid.SetColumn(rightStack, 2);
            grid.Children.Add(rightStack);

            headerBorder.Child = grid;
            return headerBorder;
        }

        private FrameworkElement CreateLeftSidebar() {
            var sidebarBorder = new Border {
                Background = _theme.SidebarBg,
                BorderBrush = _theme.SidebarBorder,
                BorderThickness = new Thickness(0, 0, 1, 0),
                Padding = new Thickness(10, 14, 10, 12)
            };

            var grid = new Grid();
            grid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) }); // 5 intuitive categories
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto }); // Unified Capture Dock

            var navStack = new StackPanel { Orientation = Orientation.Vertical };

            string[] tabLabels = new string[] {
                CleanText(_L.NavClips),
                CleanText(_L.NavVideo),
                CleanText(_L.NavAudio),
                CleanText(_L.NavHotkeys),
                CleanText(_L.NavSystem)
            };
            string[] tabIcons = new string[] {
                Icons.Clips,
                Icons.Video,
                Icons.Audio,
                Icons.Hotkeys,
                Icons.Sliders
            };

            _sidebarNavButtons.Clear();
            for (int i = 0; i < tabLabels.Length; i++) {
                int idx = i;
                var navBtn = CreateSidebarNavButton(tabIcons[i], tabLabels[i], i == _activeCategoryIndex);
                navBtn.Click += delegate { SwitchCategory(idx); };
                _sidebarNavButtons.Add(navBtn);
                navStack.Children.Add(navBtn);
            }

            Grid.SetRow(navStack, 0);
            grid.Children.Add(navStack);

            // Unified Always-Available Capture Dock
            var dockCard = new Border {
                Background = _theme.CardBg,
                BorderBrush = _theme.CardBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(11, 10, 11, 10)
            };
            var dockStack = new StackPanel { Orientation = Orientation.Vertical };

            var statusTopRow = new Grid { Margin = new Thickness(0, 0, 0, 8) };
            statusTopRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            statusTopRow.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            bool isRec = (_engine != null && _engine.IsRecording);
            _headerStatusPill = new Border {
                CornerRadius = new CornerRadius(4),
                BorderThickness = new Thickness(1),
                Padding = new Thickness(6, 2, 7, 2),
                HorizontalAlignment = HorizontalAlignment.Left,
                VerticalAlignment = VerticalAlignment.Center,
                Cursor = System.Windows.Input.Cursors.Hand,
                ToolTip = isRec ? CleanText(_L.TrayPauseBuffer) : CleanText(_L.TrayResumeBuffer)
            };
            _headerStatusPill.MouseLeftButtonDown += delegate {
                if (_engine.IsRecording) _engine.Stop(); else _engine.Start();
            };

            var stInner = new StackPanel { Orientation = Orientation.Horizontal };
            _headerStatusDot = new System.Windows.Shapes.Ellipse {
                Width = 6,
                Height = 6,
                Margin = new Thickness(0, 0, 5, 0),
                VerticalAlignment = VerticalAlignment.Center
            };
            _headerStatusText = new TextBlock {
                FontSize = 10,
                FontWeight = FontWeights.Bold,
                VerticalAlignment = VerticalAlignment.Center
            };
            stInner.Children.Add(_headerStatusDot);
            stInner.Children.Add(_headerStatusText);
            _headerStatusPill.Child = stInner;
            Grid.SetColumn(_headerStatusPill, 0);
            statusTopRow.Children.Add(_headerStatusPill);

            var encTag = new Border {
                Background = _theme.PillUnselectedBg,
                BorderBrush = _theme.PillUnselectedBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(4),
                Padding = new Thickness(5, 2, 5, 2),
                VerticalAlignment = VerticalAlignment.Center
            };
            _headerEncoderText = new TextBlock {
                Text = GetEncoderShortName(),
                FontSize = 9.5,
                FontWeight = FontWeights.SemiBold,
                FontFamily = new FontFamily("Consolas, Segoe UI"),
                Foreground = _theme.TextSecondary
            };
            encTag.Child = _headerEncoderText;
            Grid.SetColumn(encTag, 1);
            statusTopRow.Children.Add(encTag);

            dockStack.Children.Add(statusTopRow);

            // Primary Save Replay CTA (Deep Dark Navy)
            _saveReplayBtn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Height = 34,
                Background = _theme.AccentRec,
                BorderBrush = _theme.AccentRecBorder,
                BorderThickness = new Thickness(1),
                HorizontalContentAlignment = HorizontalAlignment.Center,
                Margin = new Thickness(0, 0, 0, 6)
            };
            StyleModernButton(_saveReplayBtn, 6);
            var saveStack = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            saveStack.Children.Add(Icons.CreateRecordGlyph(_theme.AccentRecFg, _theme.AccentRecFg, 12));
            _saveReplayBtnText = new TextBlock {
                FontSize = 11.5,
                FontWeight = FontWeights.SemiBold,
                Foreground = _theme.AccentRecFg,
                Margin = new Thickness(6, 0, 0, 0),
                VerticalAlignment = VerticalAlignment.Center,
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            saveStack.Children.Add(_saveReplayBtnText);
            _saveReplayBtn.Content = saveStack;
            _saveReplayBtn.MouseEnter += delegate {
                if (_saveReplayBtn.IsEnabled) {
                    _saveReplayBtn.Background = _theme.AccentRecHover;
                    _saveReplayBtn.BorderBrush = _theme.AccentRecBorder;
                }
            };
            _saveReplayBtn.MouseLeave += delegate {
                if (_saveReplayBtn.IsEnabled) {
                    _saveReplayBtn.Background = _theme.AccentRec;
                    _saveReplayBtn.BorderBrush = _theme.AccentRecBorder;
                }
            };
            _saveReplayBtn.Click += delegate { _engine.SaveClip(); };
            dockStack.Children.Add(_saveReplayBtn);

            // Secondary Long Clip CTA (if enabled)
            _saveLongBtn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Height = 28,
                Background = _theme.ButtonBg,
                BorderBrush = _theme.ButtonBorder,
                BorderThickness = new Thickness(1),
                HorizontalContentAlignment = HorizontalAlignment.Center,
                Margin = new Thickness(0, 0, 0, 6),
                Visibility = _settings.SecondaryHotkeyEnabled ? Visibility.Visible : Visibility.Collapsed
            };
            StyleModernButton(_saveLongBtn, 6);
            _saveLongBtnText = new TextBlock {
                FontSize = 11,
                FontWeight = FontWeights.Medium,
                Foreground = _theme.TextPrimary,
                VerticalAlignment = VerticalAlignment.Center
            };
            _saveLongBtn.Content = _saveLongBtnText;
            _saveLongBtn.MouseEnter += delegate { if (_saveLongBtn.IsEnabled) _saveLongBtn.Background = _theme.ButtonHoverBg; };
            _saveLongBtn.MouseLeave += delegate { if (_saveLongBtn.IsEnabled) _saveLongBtn.Background = _theme.ButtonBg; };
            _saveLongBtn.Click += delegate { _engine.SaveClip(_settings.SecondaryClipDuration); };
            dockStack.Children.Add(_saveLongBtn);

            // Buffer Pause / Resume Toggle Button
            _deckToggleBufferBtn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Height = 28,
                Background = _theme.ButtonBg,
                BorderBrush = _theme.ButtonBorder,
                BorderThickness = new Thickness(1),
                HorizontalContentAlignment = HorizontalAlignment.Center
            };
            StyleModernButton(_deckToggleBufferBtn, 6);
            var togStack = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            _deckToggleBufferIcon = Icons.Create(isRec ? Icons.Pause : Icons.Play, _theme.TextPrimary, 10.5, 1.5, true);
            _deckToggleBufferText = new TextBlock {
                Text = isRec ? CleanText(_L.TrayPauseBuffer) : CleanText(_L.TrayResumeBuffer),
                FontSize = 11,
                FontWeight = FontWeights.Medium,
                Foreground = _theme.TextPrimary,
                Margin = new Thickness(6, 0, 0, 0),
                VerticalAlignment = VerticalAlignment.Center
            };
            togStack.Children.Add(_deckToggleBufferIcon);
            togStack.Children.Add(_deckToggleBufferText);
            _deckToggleBufferBtn.Content = togStack;
            _deckToggleBufferBtn.MouseEnter += delegate { _deckToggleBufferBtn.Background = _theme.ButtonHoverBg; };
            _deckToggleBufferBtn.MouseLeave += delegate { _deckToggleBufferBtn.Background = _theme.ButtonBg; };
            _deckToggleBufferBtn.Click += delegate {
                if (_engine.IsRecording) _engine.Stop(); else _engine.Start();
            };
            dockStack.Children.Add(_deckToggleBufferBtn);

            dockCard.Child = dockStack;
            Grid.SetRow(dockCard, 1);
            grid.Children.Add(dockCard);

            sidebarBorder.Child = grid;
            return sidebarBorder;
        }

        private Button CreateSidebarNavButton(string iconPath, string label, bool isActive) {
            var btn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Height = 38,
                BorderThickness = new Thickness(1),
                Padding = new Thickness(8, 0, 10, 0),
                Margin = new Thickness(0, 0, 0, 4),
                HorizontalContentAlignment = HorizontalAlignment.Stretch,
                VerticalContentAlignment = VerticalAlignment.Center
            };
            StyleModernButton(btn, 7);

            var rowGrid = new Grid();
            rowGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(3) });
            rowGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            rowGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

            var accentBar = new Border {
                Width = 3,
                Height = 18,
                CornerRadius = new CornerRadius(1.5),
                Background = _theme.AccentRecBorder,
                VerticalAlignment = VerticalAlignment.Center
            };
            Grid.SetColumn(accentBar, 0);
            rowGrid.Children.Add(accentBar);

            var iconHost = new Border {
                Width = 22,
                Margin = new Thickness(8, 0, 8, 0),
                VerticalAlignment = VerticalAlignment.Center
            };
            var icon = Icons.Create(iconPath, _theme.TextSecondary, 14.5, 1.8);
            iconHost.Child = icon;
            Grid.SetColumn(iconHost, 1);
            rowGrid.Children.Add(iconHost);

            var tb = new TextBlock {
                Text = label,
                FontSize = 12.5,
                VerticalAlignment = VerticalAlignment.Center,
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            Grid.SetColumn(tb, 2);
            rowGrid.Children.Add(tb);

            btn.Content = rowGrid;
            btn.Tag = new SidebarNavTag {
                AccentBar = accentBar,
                Icon = icon,
                Label = tb,
                IsActive = isActive
            };

            ApplySidebarNavStyle(btn, isActive);

            btn.MouseEnter += delegate {
                var tag = btn.Tag as SidebarNavTag;
                if (tag != null && !tag.IsActive) {
                    btn.Background = _theme.RowHoverBg;
                    btn.BorderBrush = _theme.CardBorder;
                    tag.Label.Foreground = _theme.TextPrimary;
                    Icons.SetBrush(tag.Icon, _theme.TextPrimary);
                }
            };
            btn.MouseLeave += delegate {
                var tag = btn.Tag as SidebarNavTag;
                if (tag != null && !tag.IsActive) {
                    ApplySidebarNavStyle(btn, false);
                }
            };

            return btn;
        }

        private void ApplySidebarNavStyle(Button btn, bool isActive) {
            var tag = btn.Tag as SidebarNavTag;
            if (tag == null) return;
            tag.IsActive = isActive;
            if (isActive) {
                btn.Background = _theme.AccentRecSoft;
                btn.BorderBrush = _theme.AccentRecBorder;
                tag.AccentBar.Visibility = Visibility.Visible;
                tag.Label.Foreground = _theme.TextPrimary;
                tag.Label.FontWeight = FontWeights.SemiBold;
                Icons.SetBrush(tag.Icon, _theme.AccentSlate);
            } else {
                btn.Background = Brushes.Transparent;
                btn.BorderBrush = Brushes.Transparent;
                tag.AccentBar.Visibility = Visibility.Hidden;
                tag.Label.Foreground = _theme.TextSecondary;
                tag.Label.FontWeight = FontWeights.Normal;
                Icons.SetBrush(tag.Icon, _theme.TextSecondary);
            }
        }

        private Button CreateWindowHeaderButton(string iconPath, string tooltip, bool isClose, double iconSize) {
            var btn = new Button {
                Width = 40,
                Height = 41,
                Background = Brushes.Transparent,
                BorderThickness = new Thickness(0),
                Cursor = System.Windows.Input.Cursors.Hand,
                ToolTip = tooltip
            };
            StyleModernButton(btn, 0);
            WindowChrome.SetIsHitTestVisibleInChrome(btn, true);

            var icon = Icons.Create(iconPath, _theme.TextSecondary, iconSize, 1.75);
            btn.Content = icon;

            btn.MouseEnter += delegate {
                if (isClose) {
                    btn.Background = new SolidColorBrush(Color.FromRgb(186, 68, 78));
                    Icons.SetBrush(icon, Brushes.White);
                } else {
                    btn.Background = _theme.ButtonHoverBg;
                    Icons.SetBrush(icon, _theme.TextPrimary);
                }
            };

            btn.MouseLeave += delegate {
                btn.Background = Brushes.Transparent;
                Icons.SetBrush(icon, _theme.TextSecondary);
            };

            return btn;
        }

        private FrameworkElement CreateFooterBar() {
            var footerBorder = new Border {
                Background = _theme.FooterBg,
                BorderBrush = _theme.RowDivider,
                BorderThickness = new Thickness(0, 1, 0, 0),
                Padding = new Thickness(18, 0, 18, 0)
            };
            var footerGrid = new Grid();
            footerGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            footerGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            var footerLeft = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            footerLeft.Children.Add(Icons.Create(Icons.Cpu, _theme.TextMuted, 11, 1.8));
            _footerEngineText = new TextBlock {
                Text = string.Format("{0}  •  {1}  •  WASAPI {2}", GetEncoderDisplayName(), GetCaptureModeLabel(), GetAudioSampleRateLabel()),
                FontSize = 10.5,
                Foreground = _theme.TextMuted,
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(6, 0, 0, 0)
            };
            footerLeft.Children.Add(_footerEngineText);
            Grid.SetColumn(footerLeft, 0);
            footerGrid.Children.Add(footerLeft);

            var hintText = new TextBlock {
                Text = CleanText(_L.FooterEscHint),
                FontSize = 10.5,
                Foreground = _theme.TextMuted,
                VerticalAlignment = VerticalAlignment.Center
            };
            Grid.SetColumn(hintText, 1);
            footerGrid.Children.Add(hintText);

            footerBorder.Child = footerGrid;
            return footerBorder;
        }

        private void SwitchCategory(int index, bool animate = true) {
            if (index < 0 || index > 4) index = 0;
            int prevIndex = _activeCategoryIndex;
            _activeCategoryIndex = index;

            for (int i = 0; i < _sidebarNavButtons.Count; i++) {
                ApplySidebarNavStyle(_sidebarNavButtons[i], i == index);
            }

            FrameworkElement[] views = new FrameworkElement[] {
                _viewClips,
                _viewVideo,
                _viewAudio,
                _viewHotkeys,
                _viewSystem
            };

            for (int i = 0; i < views.Length; i++) {
                var v = views[i];
                if (v != null && i != index) {
                    v.BeginAnimation(UIElement.OpacityProperty, null);
                    var oldTt = v.RenderTransform as TranslateTransform;
                    if (oldTt != null) {
                        oldTt.BeginAnimation(TranslateTransform.YProperty, null);
                        oldTt.Y = 0;
                    }
                    v.Opacity = 1.0;
                    v.Visibility = Visibility.Collapsed;
                }
            }

            if (views[index] != null) {
                var targetView = views[index];
                targetView.Visibility = Visibility.Visible;
                if (animate && prevIndex != index) {
                    AnimateViewEntrance(targetView, 5.0);
                } else {
                    targetView.BeginAnimation(UIElement.OpacityProperty, null);
                    targetView.Opacity = 1.0;
                }
            }

            if (index == 0) {
                RefreshClipsList();
            }
        }

        private void AnimateViewEntrance(FrameworkElement view, double fromY) {
            if (view == null) return;
            var tt = view.RenderTransform as TranslateTransform;
            if (tt == null) {
                tt = new TranslateTransform();
                view.RenderTransform = tt;
            }
            var ease = new CubicEase { EasingMode = EasingMode.EaseOut };
            var opacityAnim = new DoubleAnimation { From = 0.0, To = 1.0, Duration = TimeSpan.FromMilliseconds(120), EasingFunction = ease };
            var slideAnim = new DoubleAnimation { From = fromY, To = 0.0, Duration = TimeSpan.FromMilliseconds(130), EasingFunction = ease };
            slideAnim.Completed += delegate { tt.BeginAnimation(TranslateTransform.YProperty, null); tt.Y = 0; };
            opacityAnim.Completed += delegate { view.BeginAnimation(UIElement.OpacityProperty, null); view.Opacity = 1.0; };
            view.BeginAnimation(UIElement.OpacityProperty, opacityAnim);
            tt.BeginAnimation(TranslateTransform.YProperty, slideAnim);
        }

        // ---------------------------------------------------------------------
        // WORKSPACE 1: SPLIT STUDIO (CLIPS LIBRARY + RIGHT RECORDER/INSPECTOR)
        // ---------------------------------------------------------------------
        private Grid CreateClipsWorkspace() {
            var split = new Grid();
            split.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            split.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1) });
            split.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(272) });

            // LEFT: Library (Header + Search + Open Folder + Toast + Scrollable Clips List)
            var leftGrid = new Grid { Margin = new Thickness(18, 14, 14, 12) };
            leftGrid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto }); // Search, count & Open Folder bar
            leftGrid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto }); // Inline toast
            leftGrid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) }); // Clips scroll

            // Toolbar
            var toolbar = new Grid { Margin = new Thickness(0, 0, 0, 10) };
            toolbar.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            toolbar.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            toolbar.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            var searchBorder = new Border {
                Background = _theme.InputBg,
                BorderBrush = _theme.InputBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
                Height = 32,
                Padding = new Thickness(10, 0, 6, 0),
                Margin = new Thickness(0, 0, 10, 0),
                VerticalAlignment = VerticalAlignment.Center
            };
            var searchGrid = new Grid();
            searchGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            searchGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            searchGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            var searchIcon = Icons.Create(Icons.Search, _theme.TextMuted, 13, 1.8);
            Grid.SetColumn(searchIcon, 0);
            searchGrid.Children.Add(searchIcon);

            var textHost = new Grid { Margin = new Thickness(7, 0, 4, 0), VerticalAlignment = VerticalAlignment.Center };
            _clipsSearchPlaceholder = new TextBlock {
                Text = CleanText(_L.ClipsSearchPlaceholder),
                FontSize = 11.5,
                Foreground = _theme.TextMuted,
                VerticalAlignment = VerticalAlignment.Center,
                IsHitTestVisible = false,
                Visibility = string.IsNullOrEmpty(_clipsSearchQuery) ? Visibility.Visible : Visibility.Collapsed
            };
            textHost.Children.Add(_clipsSearchPlaceholder);

            _clipsSearchBox = new TextBox {
                Text = _clipsSearchQuery,
                FontSize = 12,
                Foreground = _theme.TextPrimary,
                Background = Brushes.Transparent,
                BorderThickness = new Thickness(0),
                VerticalAlignment = VerticalAlignment.Center,
                VerticalContentAlignment = VerticalAlignment.Center,
                CaretBrush = _theme.TextPrimary
            };
            _clipsSearchBox.GotFocus += delegate { searchBorder.BorderBrush = _theme.InputFocusBorder; };
            _clipsSearchBox.LostFocus += delegate { searchBorder.BorderBrush = _theme.InputBorder; };
            _clipsSearchBox.TextChanged += delegate {
                _clipsSearchQuery = _clipsSearchBox.Text ?? "";
                _clipsSearchPlaceholder.Visibility = string.IsNullOrEmpty(_clipsSearchQuery) ? Visibility.Visible : Visibility.Collapsed;
                _clipsSearchClearBtn.Visibility = string.IsNullOrEmpty(_clipsSearchQuery) ? Visibility.Collapsed : Visibility.Visible;
                RefreshClipsList();
            };
            textHost.Children.Add(_clipsSearchBox);
            Grid.SetColumn(textHost, 1);
            searchGrid.Children.Add(textHost);

            _clipsSearchClearBtn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Width = 20,
                Height = 20,
                Background = Brushes.Transparent,
                BorderThickness = new Thickness(0),
                Content = Icons.Create(Icons.Close, _theme.TextMuted, 10, 1.8),
                Visibility = string.IsNullOrEmpty(_clipsSearchQuery) ? Visibility.Collapsed : Visibility.Visible
            };
            StyleModernButton(_clipsSearchClearBtn, 4);
            _clipsSearchClearBtn.Click += delegate {
                _clipsSearchBox.Text = "";
                _clipsSearchBox.Focus();
            };
            Grid.SetColumn(_clipsSearchClearBtn, 2);
            searchGrid.Children.Add(_clipsSearchClearBtn);

            searchBorder.Child = searchGrid;
            Grid.SetColumn(searchBorder, 0);
            toolbar.Children.Add(searchBorder);

            _clipsStatsText = new TextBlock {
                Text = "0  •  0.0 MB",
                FontSize = 11.5,
                FontWeight = FontWeights.Medium,
                Foreground = _theme.TextSecondary,
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(0, 0, 10, 0)
            };
            Grid.SetColumn(_clipsStatsText, 1);
            toolbar.Children.Add(_clipsStatsText);

            var openToolbarFolderBtn = CreateSecondaryActionButton(CleanText(_L.ClipsOpenFolder), Icons.Folder, false, 12.5);
            openToolbarFolderBtn.Height = 32;
            openToolbarFolderBtn.FontSize = 11.5;
            openToolbarFolderBtn.Click += delegate { OpenClipsFolder(); };
            Grid.SetColumn(openToolbarFolderBtn, 2);
            toolbar.Children.Add(openToolbarFolderBtn);

            Grid.SetRow(toolbar, 0);
            leftGrid.Children.Add(toolbar);

            // Inline Toast
            var toast = CreateToastBanner();
            Grid.SetRow(toast, 1);
            leftGrid.Children.Add(toast);

            // Scrollable Clips Container
            var listScroll = new ScrollViewer {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled
            };
            var listContainer = new StackPanel { Orientation = Orientation.Vertical };
            _emptyNotice = new TextBlock {
                Text = string.Format(CleanText(_L.ClipsEmpty), _settings.Hotkey),
                FontSize = 12,
                Foreground = _theme.TextMuted,
                Margin = new Thickness(0, 36, 0, 24),
                HorizontalAlignment = HorizontalAlignment.Center
            };
            listContainer.Children.Add(_emptyNotice);
            _clipsListPanel = new StackPanel { Orientation = Orientation.Vertical };
            listContainer.Children.Add(_clipsListPanel);
            listScroll.Content = listContainer;

            Grid.SetRow(listScroll, 2);
            leftGrid.Children.Add(listScroll);

            Grid.SetColumn(leftGrid, 0);
            split.Children.Add(leftGrid);

            // VERTICAL SEPARATOR
            var sep = new Border { Background = _theme.SidebarBorder };
            Grid.SetColumn(sep, 1);
            split.Children.Add(sep);

            // RIGHT: Selected Clip Preview & Capture Telemetry
            var rightPanel = CreateRecorderInspectorPanel();
            Grid.SetColumn(rightPanel, 2);
            split.Children.Add(rightPanel);

            return split;
        }

        private FrameworkElement CreateRecorderInspectorPanel() {
            var scroll = new ScrollViewer {
                Background = _theme.SidebarBg,
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Padding = new Thickness(14, 14, 14, 14)
            };

            var stack = new StackPanel { Orientation = Orientation.Vertical };

            // CARD A: SELECTED CLIP PREVIEW & QUICK ACTIONS
            var inspCard = new Border {
                Background = _theme.CardBg,
                BorderBrush = _theme.CardBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(14),
                Margin = new Thickness(0, 0, 0, 12)
            };
            var inspStack = new StackPanel { Orientation = Orientation.Vertical };

            inspStack.Children.Add(new TextBlock {
                Text = LText("PODGLĄD KLIPU", "CLIP PREVIEW", "CLIP-VORSCHAU", "VISTA PREVIA", "APERÇU DU CLIP", "ПЕРЕГЛЯД КЛІПУ"),
                FontSize = 10,
                FontWeight = FontWeights.SemiBold,
                Foreground = _theme.TextMuted,
                Margin = new Thickness(0, 0, 0, 8)
            });

            _inspectorThumbImg = new System.Windows.Controls.Image {
                Stretch = System.Windows.Media.Stretch.UniformToFill
            };
            RenderOptions.SetBitmapScalingMode(_inspectorThumbImg, BitmapScalingMode.HighQuality);

            var inspThumbGrid = new Grid();
            inspThumbGrid.Children.Add(_inspectorThumbImg);
            var inspPlayBadge = new Border {
                Width = 36,
                Height = 36,
                CornerRadius = new CornerRadius(18),
                Background = new SolidColorBrush(Color.FromArgb(185, 12, 13, 16)),
                BorderBrush = _theme.AccentRecBorder,
                BorderThickness = new Thickness(1.5),
                HorizontalAlignment = HorizontalAlignment.Center,
                VerticalAlignment = VerticalAlignment.Center,
                Child = Icons.Create(Icons.Play, Brushes.White, 13, 1.6, true)
            };
            inspThumbGrid.Children.Add(inspPlayBadge);

            _inspectorThumbBox = new Border {
                Height = 136,
                CornerRadius = new CornerRadius(6),
                ClipToBounds = true,
                Background = _theme.InputBg,
                BorderBrush = _theme.CardBorder,
                BorderThickness = new Thickness(1),
                Margin = new Thickness(0, 0, 0, 10),
                Cursor = System.Windows.Input.Cursors.Hand,
                Visibility = Visibility.Collapsed,
                Child = inspThumbGrid
            };
            _inspectorThumbBox.MouseEnter += delegate {
                inspPlayBadge.Background = _theme.AccentRec;
                _inspectorThumbBox.BorderBrush = _theme.AccentRecBorder;
            };
            _inspectorThumbBox.MouseLeave += delegate {
                inspPlayBadge.Background = new SolidColorBrush(Color.FromArgb(185, 12, 13, 16));
                _inspectorThumbBox.BorderBrush = _theme.CardBorder;
            };
            _inspectorThumbBox.MouseLeftButtonDown += delegate {
                if (!string.IsNullOrEmpty(_selectedClipPath) && File.Exists(_selectedClipPath)) {
                    try { Process.Start(new ProcessStartInfo(_selectedClipPath) { UseShellExecute = true }); } catch { }
                }
            };
            inspStack.Children.Add(_inspectorThumbBox);

            _inspectorTitle = new TextBlock {
                FontSize = 12.5,
                FontWeight = FontWeights.SemiBold,
                Foreground = _theme.TextPrimary,
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            inspStack.Children.Add(_inspectorTitle);

            _inspectorMeta = new TextBlock {
                FontSize = 11,
                Foreground = _theme.TextSecondary,
                Margin = new Thickness(0, 3, 0, 10),
                TextWrapping = TextWrapping.Wrap
            };
            inspStack.Children.Add(_inspectorMeta);

            _inspectorClipActions = new StackPanel {
                Orientation = Orientation.Vertical,
                Margin = new Thickness(0, 0, 0, 8),
                Visibility = Visibility.Collapsed
            };
            inspStack.Children.Add(_inspectorClipActions);

            _inspectorFolderPath = new TextBlock {
                Text = _settings.ClipsFolder,
                FontSize = 10.5,
                Foreground = _theme.TextMuted,
                TextTrimming = TextTrimming.CharacterEllipsis,
                Margin = new Thickness(0, 2, 0, 8)
            };
            inspStack.Children.Add(_inspectorFolderPath);

            _inspectorOpenFolderBtn = CreateSecondaryActionButton(CleanText(_L.ClipsOpenFolder), Icons.Folder);
            _inspectorOpenFolderBtn.HorizontalAlignment = HorizontalAlignment.Stretch;
            _inspectorOpenFolderBtn.HorizontalContentAlignment = HorizontalAlignment.Center;
            _inspectorOpenFolderBtn.Click += delegate { OpenClipsFolder(); };
            inspStack.Children.Add(_inspectorOpenFolderBtn);

            inspCard.Child = inspStack;
            stack.Children.Add(inspCard);

            // CARD B: ACTIVE BUFFER TELEMETRY SUMMARY
            var deckCard = new Border {
                Background = _theme.CardBg,
                BorderBrush = _theme.CardBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(14)
            };
            var deckStack = new StackPanel { Orientation = Orientation.Vertical };

            var statusHeader = new Grid { Margin = new Thickness(0, 0, 0, 10) };
            statusHeader.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            statusHeader.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            _deckStatusSubText = new TextBlock {
                FontSize = 11,
                FontWeight = FontWeights.Medium,
                Foreground = _theme.TextSecondary,
                VerticalAlignment = VerticalAlignment.Center
            };
            Grid.SetColumn(_deckStatusSubText, 0);
            statusHeader.Children.Add(_deckStatusSubText);

            _deckStatusPill = new Border {
                CornerRadius = new CornerRadius(4),
                BorderThickness = new Thickness(1),
                Padding = new Thickness(6, 2, 7, 2),
                VerticalAlignment = VerticalAlignment.Center
            };
            var pillInner = new StackPanel { Orientation = Orientation.Horizontal };
            _deckStatusDot = new System.Windows.Shapes.Ellipse {
                Width = 6,
                Height = 6,
                Margin = new Thickness(0, 0, 5, 0),
                VerticalAlignment = VerticalAlignment.Center
            };
            _deckStatusText = new TextBlock {
                FontSize = 10,
                FontWeight = FontWeights.Bold,
                VerticalAlignment = VerticalAlignment.Center
            };
            pillInner.Children.Add(_deckStatusDot);
            pillInner.Children.Add(_deckStatusText);
            _deckStatusPill.Child = pillInner;
            Grid.SetColumn(_deckStatusPill, 1);
            statusHeader.Children.Add(_deckStatusPill);
            deckStack.Children.Add(statusHeader);

            var statsGrid = new Grid();
            statsGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            statsGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(8) });
            statsGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            statsGrid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            statsGrid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(8) });
            statsGrid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });

            var t1 = CreateTelemetryTile(LText("Bufor", "Buffer", "Puffer", "Búfer", "Tampon", "Буфер"), out _statDurVal);
            Grid.SetRow(t1, 0); Grid.SetColumn(t1, 0); statsGrid.Children.Add(t1);

            var t2 = CreateTelemetryTile("FPS", out _statFpsVal);
            Grid.SetRow(t2, 0); Grid.SetColumn(t2, 2); statsGrid.Children.Add(t2);

            var t3 = CreateTelemetryTile("Bitrate", out _statBitVal);
            Grid.SetRow(t3, 2); Grid.SetColumn(t3, 0); statsGrid.Children.Add(t3);

            var t4 = CreateTelemetryTile(LText("Silnik", "Engine", "Engine", "Motor", "Moteur", "Рушій"), out _statEngineVal);
            Grid.SetRow(t4, 2); Grid.SetColumn(t4, 2); statsGrid.Children.Add(t4);

            deckStack.Children.Add(statsGrid);
            deckCard.Child = deckStack;
            stack.Children.Add(deckCard);

            scroll.Content = stack;
            RefreshInspector();
            return scroll;
        }

        private Border CreateTelemetryTile(string label, out TextBlock valueTb) {
            var tile = new Border {
                Background = _theme.InputBg,
                BorderBrush = _theme.RowDivider,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
                Padding = new Thickness(9, 7, 9, 7)
            };
            var st = new StackPanel { Orientation = Orientation.Vertical };
            st.Children.Add(new TextBlock {
                Text = label,
                FontSize = 10,
                Foreground = _theme.TextMuted
            });
            valueTb = new TextBlock {
                Text = "-",
                FontSize = 12,
                FontWeight = FontWeights.SemiBold,
                FontFamily = new FontFamily("Consolas, Segoe UI"),
                Foreground = _theme.TextPrimary,
                Margin = new Thickness(0, 2, 0, 0),
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            st.Children.Add(valueTb);
            tile.Child = st;
            return tile;
        }

        private void RefreshInspector() {
            if (_inspectorTitle == null || _inspectorMeta == null || _inspectorClipActions == null) return;

            if (!string.IsNullOrEmpty(_selectedClipPath) && File.Exists(_selectedClipPath)) {
                var fi = new FileInfo(_selectedClipPath);
                double mb = fi.Length / (1024.0 * 1024.0);
                _inspectorTitle.Text = fi.Name;
                _inspectorMeta.Text = string.Format("{0:0.1} MB  •  {1}", mb, fi.LastWriteTime.ToString("dd.MM.yyyy HH:mm:ss"));

                if (_inspectorThumbBox != null && _inspectorThumbImg != null) {
                    _inspectorThumbBox.Visibility = Visibility.Visible;
                    _inspectorThumbImg.Source = null;
                    RequestClipThumbnail(fi, _inspectorThumbImg, null, _clipsRenderGeneration);
                }

                _inspectorClipActions.Children.Clear();

                var pBtn = new Button {
                    Cursor = System.Windows.Input.Cursors.Hand,
                    Height = 32,
                    Background = _theme.AccentRec,
                    BorderBrush = _theme.AccentRecBorder,
                    BorderThickness = new Thickness(1),
                    HorizontalContentAlignment = HorizontalAlignment.Center,
                    Margin = new Thickness(0, 0, 0, 6)
                };
                StyleModernButton(pBtn, 6);
                var pStack = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
                pStack.Children.Add(Icons.Create(Icons.Play, _theme.AccentRecFg, 11, 1.5, true));
                pStack.Children.Add(new TextBlock {
                    Text = CleanText(_L.ClipsPlay),
                    FontSize = 11.5,
                    FontWeight = FontWeights.SemiBold,
                    Foreground = _theme.AccentRecFg,
                    Margin = new Thickness(6, 0, 0, 0),
                    VerticalAlignment = VerticalAlignment.Center
                });
                pBtn.Content = pStack;
                pBtn.MouseEnter += delegate { pBtn.Background = _theme.AccentRecHover; };
                pBtn.MouseLeave += delegate { pBtn.Background = _theme.AccentRec; };
                pBtn.Click += delegate {
                    try { Process.Start(new ProcessStartInfo(fi.FullName) { UseShellExecute = true }); } catch { }
                };
                _inspectorClipActions.Children.Add(pBtn);

                var row2 = new Grid();
                row2.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                row2.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(6) });
                row2.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

                var tBtn = CreateSecondaryActionButton(CleanText(_L.ClipsTrimBtn), Icons.Scissors, false, 11);
                tBtn.Height = 28;
                tBtn.FontSize = 11;
                tBtn.HorizontalAlignment = HorizontalAlignment.Stretch;
                tBtn.HorizontalContentAlignment = HorizontalAlignment.Center;
                tBtn.Click += delegate { ShowTrimDialog(fi.FullName); };
                Grid.SetColumn(tBtn, 0);
                row2.Children.Add(tBtn);

                var rBtn = CreateSecondaryActionButton("Explorer", Icons.Folder, false, 11);
                rBtn.Height = 28;
                rBtn.FontSize = 11;
                rBtn.HorizontalAlignment = HorizontalAlignment.Stretch;
                rBtn.HorizontalContentAlignment = HorizontalAlignment.Center;
                rBtn.Click += delegate {
                    try { Process.Start("explorer.exe", string.Format("/select,\"{0}\"", fi.FullName)); } catch { }
                };
                Grid.SetColumn(rBtn, 2);
                row2.Children.Add(rBtn);

                _inspectorClipActions.Children.Add(row2);
                _inspectorClipActions.Visibility = Visibility.Visible;
            } else {
                _selectedClipPath = null;
                if (_inspectorThumbBox != null) _inspectorThumbBox.Visibility = Visibility.Collapsed;
                if (_inspectorThumbImg != null) _inspectorThumbImg.Source = null;
                _inspectorTitle.Text = CleanText(_L.VideoFolderTitle);
                _inspectorMeta.Text = CleanText(_L.VideoFolderSub);
                _inspectorClipActions.Visibility = Visibility.Collapsed;
            }

            if (_inspectorFolderPath != null) {
                _inspectorFolderPath.Text = _settings.ClipsFolder;
            }
        }

        private FrameworkElement CreateToastBanner() {
            _toastBanner = new Border {
                Background = _theme.StatusBadgeBg,
                BorderBrush = _theme.StatusBadgeBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
                Padding = new Thickness(11, 6, 9, 6),
                Margin = new Thickness(0, 0, 0, 10),
                Visibility = Visibility.Collapsed
            };

            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            _toastIconHost = new Border {
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(0, 0, 9, 0),
                Child = Icons.Create(Icons.Check, _theme.StatusLiveDot, 14, 2.0)
            };
            Grid.SetColumn(_toastIconHost, 0);
            grid.Children.Add(_toastIconHost);

            _toastText = new TextBlock {
                Text = CleanText(_L.ToastClipSaved),
                FontSize = 11.5,
                FontWeight = FontWeights.Medium,
                Foreground = _theme.StatusBadgeFg,
                VerticalAlignment = VerticalAlignment.Center,
                TextTrimming = TextTrimming.CharacterEllipsis
            };
            Grid.SetColumn(_toastText, 1);
            grid.Children.Add(_toastText);

            _toastOpenBtn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Background = _theme.ButtonBg,
                BorderBrush = _theme.ButtonBorder,
                BorderThickness = new Thickness(1),
                Foreground = _theme.TextPrimary,
                FontWeight = FontWeights.SemiBold,
                FontSize = 11,
                Padding = new Thickness(9, 3, 9, 3),
                Margin = new Thickness(10, 0, 0, 0),
                Content = CleanText(_L.ToastPlayNow)
            };
            StyleModernButton(_toastOpenBtn, 5);
            _toastOpenBtn.MouseEnter += delegate { _toastOpenBtn.Background = _theme.ButtonHoverBg; };
            _toastOpenBtn.MouseLeave += delegate { _toastOpenBtn.Background = _theme.ButtonBg; };
            _toastOpenBtn.Click += delegate {
                if (!string.IsNullOrEmpty(_lastSavedClipPath)) {
                    try { Process.Start(new ProcessStartInfo(_lastSavedClipPath) { UseShellExecute = true }); } catch { }
                }
            };
            Grid.SetColumn(_toastOpenBtn, 2);
            grid.Children.Add(_toastOpenBtn);

            _toastBanner.Child = grid;
            return _toastBanner;
        }

        // ---------------------------------------------------------------------
        // WORKSPACE 2: VIDEO & BUFFER (2-COLUMN STUDIO GRID)
        // ---------------------------------------------------------------------
        private ScrollViewer CreateVideoWorkspace() {
            var scroll = new ScrollViewer {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Padding = new Thickness(22, 16, 22, 16)
            };

            var rootStack = new StackPanel { Orientation = Orientation.Vertical };
            rootStack.Children.Add(CreateSettingsSectionHeader(CleanText(_L.SectionHeaderVideo), CleanText(_L.SectionHeaderVideoSub)));

            var cols = CreateTwoColumnGrid();

            // LEFT COLUMN: Source, Engine, Cursor, Hardware GPU
            var leftStack = new StackPanel { Orientation = Orientation.Vertical };

            var sourceCard = CreateSettingsCard();
            var sourceStack = new StackPanel { Orientation = Orientation.Vertical };

            var screenSelector = CreateScreenSelector();
            sourceStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.VideoScreenTitle), CleanText(_L.VideoScreenSub), screenSelector));
            sourceStack.Children.Add(CreateRowDivider());

            _enginePillsStack = new StackPanel { Orientation = Orientation.Horizontal };
            _engineButtons.Clear();

            var ddaBtn = CreateSegmentButton(CleanText(_L.VideoEngineDda), _settings.CaptureEngine != "GDI");
            ddaBtn.Click += delegate {
                _settings.CaptureEngine = "DirectX";
                _settings.Save();
                UpdatePillGroup(_engineButtons, CleanText(_L.VideoEngineDda));
                UpdateCaptureBarInfo();
                RestartBufferWithNewSettings();
            };
            _engineButtons.Add(ddaBtn);
            _enginePillsStack.Children.Add(ddaBtn);

            var gdiBtn = CreateSegmentButton(CleanText(_L.VideoEngineGdi), _settings.CaptureEngine == "GDI");
            gdiBtn.Click += delegate {
                _settings.CaptureEngine = "GDI";
                _settings.Save();
                UpdatePillGroup(_engineButtons, CleanText(_L.VideoEngineGdi));
                UpdateCaptureBarInfo();
                RestartBufferWithNewSettings();
            };
            _engineButtons.Add(gdiBtn);
            _enginePillsStack.Children.Add(gdiBtn);

            sourceStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.VideoEngineTitle), CleanText(_L.VideoEngineSub), _enginePillsStack));
            sourceStack.Children.Add(CreateRowDivider());

            var cursorToggle = new RewindToggle(_settings.CaptureCursor);
            cursorToggle.CheckedChanged += delegate(bool isChecked) {
                _settings.CaptureCursor = isChecked;
                _settings.Save();
                RestartBufferWithNewSettings();
            };
            sourceStack.Children.Add(CreateSettingsRow(CleanText(_L.VideoCursorTitle), CleanText(_L.VideoCursorSub), cursorToggle));
            sourceCard.Child = sourceStack;
            leftStack.Children.Add(sourceCard);

            // Hardware GPU Badge Card
            var gpuCard = CreateSettingsCard();
            var gpuRowStack = new StackPanel { Orientation = Orientation.Vertical };
            var gpuPill = new Border {
                Background = _theme.StatusBadgeBg,
                BorderBrush = _theme.StatusBadgeBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
                Padding = new Thickness(9, 4, 9, 4),
                HorizontalAlignment = HorizontalAlignment.Left
            };
            var gpuInner = new StackPanel { Orientation = Orientation.Horizontal };
            gpuInner.Children.Add(Icons.Create(Icons.Cpu, _theme.StatusBadgeFg, 13, 1.8));
            _videoGpuBadgeText = new TextBlock {
                Text = GetEncoderDisplayName(),
                FontSize = 11.5,
                FontWeight = FontWeights.SemiBold,
                Foreground = _theme.StatusBadgeFg,
                Margin = new Thickness(6, 0, 0, 0),
                VerticalAlignment = VerticalAlignment.Center
            };
            gpuInner.Children.Add(_videoGpuBadgeText);
            gpuPill.Child = gpuInner;
            gpuRowStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.VideoGpuTitle), CleanText(_L.VideoGpuSub), gpuPill));
            gpuCard.Child = gpuRowStack;
            leftStack.Children.Add(gpuCard);

            Grid.SetColumn(leftStack, 0);
            cols.Children.Add(leftStack);

            // RIGHT COLUMN: Duration, FPS, Bitrate, Output Folder
            var rightStack = new StackPanel { Orientation = Orientation.Vertical };

            var encCard = CreateSettingsCard();
            var encStack = new StackPanel { Orientation = Orientation.Vertical };

            _durationContainer = new Border { VerticalAlignment = VerticalAlignment.Center };
            _fpsContainer = new Border { VerticalAlignment = VerticalAlignment.Center };
            _bitrateContainer = new Border { VerticalAlignment = VerticalAlignment.Center };

            _durationPillsStack = new StackPanel { Orientation = Orientation.Horizontal };
            int[] durations = new int[] { 15, 30, 60, 120 };
            _durationButtons.Clear();
            foreach (var d in durations) {
                int sec = d;
                var btn = CreateSegmentButton(sec + "s", _settings.ClipDuration == sec);
                btn.Click += delegate {
                    _settings.ClipDuration = sec;
                    _settings.Save();
                    UpdatePillGroup(_durationButtons, sec + "s");
                    UpdateCaptureBarInfo();
                    RestartBufferWithNewSettings();
                };
                _durationButtons.Add(btn);
                _durationPillsStack.Children.Add(btn);
            }
            encStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.VideoDurationTitle), CleanText(_L.VideoDurationSub), _durationContainer));
            encStack.Children.Add(CreateRowDivider());

            _fpsPillsStack = new StackPanel { Orientation = Orientation.Horizontal };
            int[] fpsList = new int[] { 30, 60, 120, 144 };
            _fpsButtons.Clear();
            foreach (var f in fpsList) {
                int fpsVal = f;
                var btn = CreateSegmentButton(fpsVal + " FPS", _settings.Fps == fpsVal);
                btn.Click += delegate {
                    _settings.Fps = fpsVal;
                    _settings.Save();
                    UpdatePillGroup(_fpsButtons, fpsVal + " FPS");
                    UpdateCaptureBarInfo();
                    RestartBufferWithNewSettings();
                };
                _fpsButtons.Add(btn);
                _fpsPillsStack.Children.Add(btn);
            }
            encStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.VideoFpsTitle), CleanText(_L.VideoFpsSub), _fpsContainer));
            encStack.Children.Add(CreateRowDivider());

            _bitratePillsStack = new StackPanel { Orientation = Orientation.Horizontal };
            string[] bitrates = new string[] { "8M", "12M", "16M" };
            _bitrateButtons.Clear();
            foreach (var b in bitrates) {
                string bitVal = b;
                var btn = CreateSegmentButton(bitVal.Replace("M", " Mbps"), _settings.Bitrate == bitVal);
                btn.Click += delegate {
                    _settings.Bitrate = bitVal;
                    _settings.Save();
                    UpdatePillGroup(_bitrateButtons, bitVal.Replace("M", " Mbps"));
                    UpdateCaptureBarInfo();
                    RestartBufferWithNewSettings();
                };
                _bitrateButtons.Add(btn);
                _bitratePillsStack.Children.Add(btn);
            }
            encStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.VideoBitrateTitle), CleanText(_L.VideoBitrateSub), _bitrateContainer));
            UpdateVideoSettingsControls();

            encCard.Child = encStack;
            rightStack.Children.Add(encCard);

            // Output folder card
            var folderCard = CreateSettingsCard();
            var folderStack = new StackPanel { Orientation = Orientation.Vertical };
            _folderPathText = new TextBlock {
                Text = _settings.ClipsFolder,
                FontSize = 11.5,
                Foreground = _theme.TextSecondary,
                TextTrimming = TextTrimming.CharacterEllipsis,
                Margin = new Thickness(0, 0, 0, 8)
            };
            var folderBtns = new StackPanel { Orientation = Orientation.Horizontal };
            var changeFolderBtn = CreateSecondaryActionButton(CleanText(_L.VideoFolderBtn), null);
            changeFolderBtn.Margin = new Thickness(0, 0, 6, 0);
            changeFolderBtn.Click += delegate {
                var fbd = new FolderBrowserDialog {
                    Description = CleanText(_L.VideoFolderSub),
                    SelectedPath = _settings.ClipsFolder
                };
                if (fbd.ShowDialog() == System.Windows.Forms.DialogResult.OK) {
                    _settings.ClipsFolder = fbd.SelectedPath;
                    _settings.Save();
                    _folderPathText.Text = _settings.ClipsFolder;
                    RefreshInspector();
                    RefreshClipsList();
                }
            };
            folderBtns.Children.Add(changeFolderBtn);

            var openFldBtn = CreateSecondaryActionButton(CleanText(_L.ClipsRevealBtn), Icons.Folder);
            openFldBtn.Click += delegate { OpenClipsFolder(); };
            folderBtns.Children.Add(openFldBtn);

            var folderBody = new StackPanel { Orientation = Orientation.Vertical };
            folderBody.Children.Add(_folderPathText);
            folderBody.Children.Add(folderBtns);
            folderStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.VideoFolderTitle), CleanText(_L.VideoFolderSub), folderBody));
            folderCard.Child = folderStack;
            rightStack.Children.Add(folderCard);

            Grid.SetColumn(rightStack, 2);
            cols.Children.Add(rightStack);

            rootStack.Children.Add(cols);
            scroll.Content = rootStack;
            return scroll;
        }

        // ---------------------------------------------------------------------
        // WORKSPACE 3: AUDIO MIXER & SOUND FEEDBACK (2-COLUMN STUDIO GRID)
        // ---------------------------------------------------------------------
        private ScrollViewer CreateAudioWorkspace() {
            var scroll = new ScrollViewer {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Padding = new Thickness(22, 16, 22, 16)
            };

            var rootStack = new StackPanel { Orientation = Orientation.Vertical };
            rootStack.Children.Add(CreateSettingsSectionHeader(
                CleanText(_L.SectionHeaderAudio),
                CleanText(_L.SectionHeaderAudioSub)
            ));

            var cols = CreateTwoColumnGrid();

            // LEFT COLUMN: Microphone & Volume Mixer
            var leftStack = new StackPanel { Orientation = Orientation.Vertical };
            var audioCard = CreateSettingsCard();
            var audioStack = new StackPanel { Orientation = Orientation.Vertical };

            var micSelector = CreateMicSelector();
            audioStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.AudioMicDeviceTitle), CleanText(_L.AudioMicDeviceSub), micSelector));
            audioStack.Children.Add(CreateRowDivider());

            // Game Volume
            _sysVolContainer = new Border();
            _sysVolBox = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            _sysVolSlider = new Slider {
                Minimum = 0, Maximum = 150, Value = Math.Min(150, _settings.SystemVolumePercent),
                IsSnapToTickEnabled = true, TickFrequency = 5, Width = 170, Height = 20,
                Cursor = System.Windows.Input.Cursors.Hand, VerticalAlignment = VerticalAlignment.Center
            };
            _sysVolLabel = new TextBlock {
                Text = _settings.SystemVolumePercent + "%", FontSize = 12, FontWeight = FontWeights.SemiBold,
                FontFamily = new FontFamily("Consolas, Segoe UI"), Foreground = _theme.TextPrimary,
                Width = 44, TextAlignment = TextAlignment.Right, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(8, 0, 0, 0)
            };
            _sysVolSlider.ValueChanged += delegate {
                if (_isUpdatingAudioSliders) return;
                int val = (int)_sysVolSlider.Value;
                _settings.SystemVolumePercent = val;
                _sysVolLabel.Text = val + "%";
                _engine.UpdateAudioVolumes(_settings.SystemVolumePercent, _settings.MicVolumePercent);
            };
            _sysVolSlider.PreviewMouseUp += delegate { _settings.Save(); };
            _sysVolBox.Children.Add(_sysVolSlider);
            _sysVolBox.Children.Add(_sysVolLabel);
            _sysVolContainer.Child = _sysVolBox;
            audioStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.AudioSysVolTitle), CleanText(_L.AudioSysVolSub), _sysVolContainer));
            audioStack.Children.Add(CreateRowDivider());

            // Mic Volume
            _micVolContainer = new Border();
            _micVolBox = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            _micVolSlider = new Slider {
                Minimum = 0, Maximum = 150, Value = Math.Min(150, _settings.MicVolumePercent),
                IsSnapToTickEnabled = true, TickFrequency = 5, Width = 170, Height = 20,
                Cursor = System.Windows.Input.Cursors.Hand, VerticalAlignment = VerticalAlignment.Center
            };
            _micVolLabel = new TextBlock {
                Text = _settings.MicVolumePercent + "%", FontSize = 12, FontWeight = FontWeights.SemiBold,
                FontFamily = new FontFamily("Consolas, Segoe UI"), Foreground = _theme.TextPrimary,
                Width = 44, TextAlignment = TextAlignment.Right, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(8, 0, 0, 0)
            };
            _micVolSlider.ValueChanged += delegate {
                if (_isUpdatingAudioSliders) return;
                int val = (int)_micVolSlider.Value;
                _settings.MicVolumePercent = val;
                _micVolLabel.Text = val + "%";
                _engine.UpdateAudioVolumes(_settings.SystemVolumePercent, _settings.MicVolumePercent);
            };
            _micVolSlider.PreviewMouseUp += delegate { _settings.Save(); };
            _micVolBox.Children.Add(_micVolSlider);
            _micVolBox.Children.Add(_micVolLabel);
            _micVolContainer.Child = _micVolBox;
            audioStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.AudioMicVolTitle), CleanText(_L.AudioMicVolSub), _micVolContainer));
            audioStack.Children.Add(CreateRowDivider());

            var multiTrackToggle = new RewindToggle(_settings.SeparateAudioTracks);
            multiTrackToggle.CheckedChanged += delegate(bool isChecked) {
                _settings.SeparateAudioTracks = isChecked;
                _settings.Save();
                RestartBufferWithNewSettings();
            };
            audioStack.Children.Add(CreateSettingsRow(CleanText(_L.AudioSeparateTracksTitle), CleanText(_L.AudioSeparateTracksSub), multiTrackToggle));
            audioCard.Child = audioStack;
            leftStack.Children.Add(audioCard);

            Grid.SetColumn(leftStack, 0);
            cols.Children.Add(leftStack);

            // RIGHT COLUMN: Sound Feedback Presets & Custom Audio
            var rightStack = new StackPanel { Orientation = Orientation.Vertical };
            var soundCard = CreateSettingsCard();
            var soundStack = new StackPanel { Orientation = Orientation.Vertical };

            var soundToggle = new RewindToggle(_settings.PlaySound);
            soundToggle.CheckedChanged += delegate(bool isChecked) {
                _settings.PlaySound = isChecked;
                _settings.Save();
            };
            soundStack.Children.Add(CreateSettingsRow(CleanText(_L.AudioPlaySoundTitle), CleanText(_L.AudioPlaySoundSub), soundToggle));
            soundStack.Children.Add(CreateRowDivider());

            var presetsWrap = new WrapPanel { Orientation = Orientation.Horizontal };
            string[] presetLabels = new string[] {
                CleanText(_L.SoundPresetDefault), CleanText(_L.SoundPresetShutter),
                CleanText(_L.SoundPresetDing), CleanText(_L.SoundPresetRetro), CleanText(_L.SoundPresetCustom)
            };
            string[] presetKeys = new string[] { "Default", "Shutter", "Ding", "Retro", "Custom" };
            _soundPresetButtons.Clear();
            for (int i = 0; i < presetKeys.Length; i++) {
                string key = presetKeys[i];
                string label = presetLabels[i];
                var btn = CreateSegmentButton(label, _settings.SoundPreset == key);
                btn.Margin = new Thickness(0, 0, 5, 5);
                btn.Click += delegate {
                    _settings.SoundPreset = key;
                    _settings.Save();
                    SoundEffect.Configure(_settings);
                    UpdatePillGroup(_soundPresetButtons, label);
                    SoundEffect.PlayPreview(_settings.SoundPreset, _settings.CustomSoundPath);
                };
                _soundPresetButtons.Add(btn);
                presetsWrap.Children.Add(btn);
            }
            soundStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.AudioPresetTitle), CleanText(_L.AudioPresetSub), presetsWrap));
            soundStack.Children.Add(CreateRowDivider());

            var customFileRow = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            _customSoundPathText = new TextBlock {
                Text = string.IsNullOrEmpty(_settings.CustomSoundPath) ? CleanText(_L.SoundCustomEmpty) : Path.GetFileName(_settings.CustomSoundPath),
                FontSize = 11.5, Foreground = _theme.TextSecondary, VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(0, 0, 10, 0), MaxWidth = 170, TextTrimming = TextTrimming.CharacterEllipsis
            };
            customFileRow.Children.Add(_customSoundPathText);
            var pickSoundBtn = CreateSecondaryActionButton(CleanText(_L.AudioCustomBtn), null);
            pickSoundBtn.Click += delegate {
                var ofd = new OpenFileDialog {
                    Title = CleanText(_L.AudioCustomTitle),
                    Filter = "Audio Files (*.wav;*.mp3)|*.wav;*.mp3|All Files (*.*)|*.*"
                };
                if (ofd.ShowDialog() == System.Windows.Forms.DialogResult.OK) {
                    _settings.CustomSoundPath = ofd.FileName;
                    _settings.SoundPreset = "Custom";
                    _settings.Save();
                    _customSoundPathText.Text = Path.GetFileName(ofd.FileName);
                    SoundEffect.Configure(_settings);
                    UpdatePillGroup(_soundPresetButtons, CleanText(_L.SoundPresetCustom));
                    SoundEffect.PlayPreview("Custom", ofd.FileName);
                }
            };
            customFileRow.Children.Add(pickSoundBtn);
            soundStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.AudioCustomTitle), CleanText(_L.AudioCustomSub), customFileRow));

            soundCard.Child = soundStack;
            rightStack.Children.Add(soundCard);
            UpdateAudioSettingsControls();

            Grid.SetColumn(rightStack, 2);
            cols.Children.Add(rightStack);

            rootStack.Children.Add(cols);
            scroll.Content = rootStack;
            return scroll;
        }

        // ---------------------------------------------------------------------
        // WORKSPACE 4: HOTKEYS (2-COLUMN DEDICATED KEYBINDINGS)
        // ---------------------------------------------------------------------
        private ScrollViewer CreateHotkeysWorkspace() {
            var scroll = new ScrollViewer {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Padding = new Thickness(22, 16, 22, 16)
            };

            var rootStack = new StackPanel { Orientation = Orientation.Vertical };
            rootStack.Children.Add(CreateSettingsSectionHeader(
                CleanText(_L.SectionHeaderHotkeys),
                CleanText(_L.SectionHeaderHotkeysSub)
            ));

            var cols = CreateTwoColumnGrid();

            // LEFT COLUMN: Primary Replay Hotkey + Global Registration Status
            var leftStack = new StackPanel { Orientation = Orientation.Vertical };
            var hkCard = CreateSettingsCard();
            var hkStack = new StackPanel { Orientation = Orientation.Vertical };

            _hotkeyContainer = new Border { VerticalAlignment = VerticalAlignment.Center };
            _hotkeyPillsStack = new StackPanel { Orientation = Orientation.Horizontal };
            string[] hotkeys = new string[] { "F8", "F9", "F10", "Alt+C" };
            _hotkeyButtons.Clear();
            foreach (var h in hotkeys) {
                string hk = h;
                var btn = CreateSegmentButton(hk, _settings.Hotkey == hk);
                btn.Click += delegate {
                    _settings.Hotkey = hk;
                    _settings.Save();
                    UpdateHotkeyControls();
                    UpdateCaptureBarInfo();
                    RegisterGlobalHotkey();
                };
                _hotkeyButtons.Add(btn);
                _hotkeyPillsStack.Children.Add(btn);
            }
            hkStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.HotkeyTitle), CleanText(_L.HotkeySub), _hotkeyContainer));
            hkStack.Children.Add(CreateRowDivider());

            var activeIndicator = new Border {
                Background = _theme.StatusBadgeBg,
                BorderBrush = _theme.StatusBadgeBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
                Padding = new Thickness(9, 4, 9, 4),
                HorizontalAlignment = HorizontalAlignment.Left
            };
            var indStack = new StackPanel { Orientation = Orientation.Horizontal };
            indStack.Children.Add(Icons.Create(Icons.Check, _theme.StatusBadgeFg, 12, 2.2));
            indStack.Children.Add(new TextBlock {
                Text = CleanText(_L.HotkeyBadgeText),
                FontSize = 11.5, FontWeight = FontWeights.Medium, Foreground = _theme.StatusBadgeFg,
                Margin = new Thickness(6, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center
            });
            activeIndicator.Child = indStack;
            hkStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.HotkeyGlobalTitle), CleanText(_L.HotkeyGlobalSub), activeIndicator));

            hkCard.Child = hkStack;
            leftStack.Children.Add(hkCard);

            Grid.SetColumn(leftStack, 0);
            cols.Children.Add(leftStack);

            // RIGHT COLUMN: Secondary Long Clip Hotkey
            var rightStack = new StackPanel { Orientation = Orientation.Vertical };
            var hk2Card = CreateSettingsCard();
            var hk2Stack = new StackPanel { Orientation = Orientation.Vertical };

            var secToggle = new RewindToggle(_settings.SecondaryHotkeyEnabled);
            secToggle.CheckedChanged += delegate(bool isChecked) {
                _settings.SecondaryHotkeyEnabled = isChecked;
                _settings.Save();
                UpdateCaptureBarInfo();
                RegisterGlobalHotkey();
            };
            hk2Stack.Children.Add(CreateSettingsRow(CleanText(_L.HotkeySecondaryTitle), CleanText(_L.HotkeySecondarySub), secToggle));
            hk2Stack.Children.Add(CreateRowDivider());

            _secHotkeyContainer = new Border { VerticalAlignment = VerticalAlignment.Center };
            _secHotkeyPillsStack = new StackPanel { Orientation = Orientation.Horizontal };
            string[] secKeys = new string[] { "F7", "F11", "F12", "Alt+F8" };
            _secHotkeyButtons.Clear();
            foreach (var sk in secKeys) {
                string keyVal = sk;
                var btn = CreateSegmentButton(keyVal, _settings.SecondaryHotkey == keyVal);
                btn.Click += delegate {
                    _settings.SecondaryHotkey = keyVal;
                    _settings.Save();
                    UpdateHotkeyControls();
                    UpdateCaptureBarInfo();
                    RegisterGlobalHotkey();
                };
                _secHotkeyButtons.Add(btn);
                _secHotkeyPillsStack.Children.Add(btn);
            }
            hk2Stack.Children.Add(CreateStackedSettingBlock(CleanText(_L.HotkeySecondaryKeyTitle), CleanText(_L.HotkeySecondaryKeySub), _secHotkeyContainer));
            hk2Stack.Children.Add(CreateRowDivider());

            _secDurationContainer = new Border { VerticalAlignment = VerticalAlignment.Center };
            _secDurationPillsStack = new StackPanel { Orientation = Orientation.Horizontal };
            int[] secDurs = new int[] { 60, 120, 180, 300 };
            _secDurationButtons.Clear();
            foreach (var sd in secDurs) {
                int durVal = sd;
                var btn = CreateSegmentButton(durVal + "s", _settings.SecondaryClipDuration == durVal);
                btn.Click += delegate {
                    _settings.SecondaryClipDuration = durVal;
                    _settings.Save();
                    UpdatePillGroup(_secDurationButtons, durVal + "s");
                    UpdateCaptureBarInfo();
                    RestartBufferWithNewSettings();
                };
                _secDurationButtons.Add(btn);
                _secDurationPillsStack.Children.Add(btn);
            }
            hk2Stack.Children.Add(CreateStackedSettingBlock(CleanText(_L.HotkeySecondaryDurationTitle), CleanText(_L.HotkeySecondaryDurationSub), _secDurationContainer));
            UpdateHotkeyControls();

            hk2Card.Child = hk2Stack;
            rightStack.Children.Add(hk2Card);

            Grid.SetColumn(rightStack, 2);
            cols.Children.Add(rightStack);

            rootStack.Children.Add(cols);
            scroll.Content = rootStack;
            return scroll;
        }

        // ---------------------------------------------------------------------
        // WORKSPACE 4: SYSTEM, SHORTCUTS, STORAGE & ABOUT (2-COLUMN STUDIO GRID)
        // ---------------------------------------------------------------------
        private ScrollViewer CreateSystemWorkspace() {
            var scroll = new ScrollViewer {
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
                Padding = new Thickness(22, 16, 22, 16)
            };

            var rootStack = new StackPanel { Orientation = Orientation.Vertical };
            rootStack.Children.Add(CreateSettingsSectionHeader(CleanText(_L.SectionHeaderSystem), CleanText(_L.SectionHeaderSystemSub)));

            var cols = CreateTwoColumnGrid();

            // LEFT COLUMN: Appearance, Language, Advanced Mode, Startup & Windows Shortcuts
            var leftStack = new StackPanel { Orientation = Orientation.Vertical };

            var prefCard = CreateSettingsCard();
            var prefStack = new StackPanel { Orientation = Orientation.Vertical };

            var langSelector = CreateLanguageSelector();
            prefStack.Children.Add(CreateSettingsRow(CleanText(_L.SystemLangTitle), CleanText(_L.SystemLangSub), langSelector));
            prefStack.Children.Add(CreateRowDivider());

            var themeBtnStack = new StackPanel { Orientation = Orientation.Horizontal };
            _themeButtons.Clear();
            var darkBtn = CreateSegmentButtonWithIcon(Icons.Moon, CleanText(_L.ThemeDark), _theme.IsDark);
            darkBtn.Click += delegate { ApplyTheme(true); };
            _themeButtons.Add(darkBtn);
            themeBtnStack.Children.Add(darkBtn);

            var lightBtn = CreateSegmentButtonWithIcon(Icons.Sun, CleanText(_L.ThemeLight), !_theme.IsDark);
            lightBtn.Click += delegate { ApplyTheme(false); };
            _themeButtons.Add(lightBtn);
            themeBtnStack.Children.Add(lightBtn);
            prefStack.Children.Add(CreateSettingsRow(CleanText(_L.SystemThemeTitle), CleanText(_L.SystemThemeSub), themeBtnStack));
            prefStack.Children.Add(CreateRowDivider());

            var hudToggle = new RewindToggle(_settings.ShowNotification);
            hudToggle.CheckedChanged += delegate(bool isChecked) {
                _settings.ShowNotification = isChecked;
                _settings.Save();
            };
            prefStack.Children.Add(CreateSettingsRow(CleanText(_L.SystemHudTitle), CleanText(_L.SystemHudSub), hudToggle));
            prefStack.Children.Add(CreateRowDivider());

            var advToggle = new RewindToggle(_settings.AdvancedMode);
            advToggle.CheckedChanged += delegate(bool isChecked) {
                _settings.AdvancedMode = isChecked;
                _settings.Save();
                UpdateVideoSettingsControls();
                UpdateAudioSettingsControls();
                UpdateHotkeyControls();
            };
            prefStack.Children.Add(CreateSettingsRow(CleanText(_L.AdvancedModeTitle), CleanText(_L.AdvancedModeSub), advToggle));
            prefCard.Child = prefStack;
            leftStack.Children.Add(prefCard);

            // Windows Startup & Shortcuts Card
            var winCard = CreateSettingsCard();
            var winStack = new StackPanel { Orientation = Orientation.Vertical };

            var autostartToggle = new RewindToggle(AutostartHelper.IsAutostartEnabled());
            autostartToggle.CheckedChanged += delegate(bool isChecked) {
                AutostartHelper.SetAutostart(isChecked);
                _settings.AutoStart = isChecked;
                _settings.Save();
            };
            winStack.Children.Add(CreateSettingsRow(CleanText(_L.SystemAutostartTitle), CleanText(_L.SystemAutostartSub), autostartToggle));
            winStack.Children.Add(CreateRowDivider());

            var startMinToggle = new RewindToggle(_settings.StartMinimized);
            startMinToggle.CheckedChanged += delegate(bool isChecked) {
                _settings.StartMinimized = isChecked;
                _settings.Save();
            };
            winStack.Children.Add(CreateSettingsRow(CleanText(_L.SystemStartMinTitle), CleanText(_L.SystemStartMinSub), startMinToggle));
            winStack.Children.Add(CreateRowDivider());

            var desktopShortcutToggle = new RewindToggle(ShortcutHelper.IsDesktopShortcutCreated());
            desktopShortcutToggle.CheckedChanged += delegate(bool isChecked) {
                ShortcutHelper.SetDesktopShortcut(isChecked);
            };
            winStack.Children.Add(CreateSettingsRow(CleanText(_L.SystemDesktopShortcutTitle), CleanText(_L.SystemDesktopShortcutSub), desktopShortcutToggle));
            winStack.Children.Add(CreateRowDivider());

            var startMenuShortcutToggle = new RewindToggle(ShortcutHelper.IsStartMenuShortcutCreated());
            startMenuShortcutToggle.CheckedChanged += delegate(bool isChecked) {
                ShortcutHelper.SetStartMenuShortcut(isChecked);
            };
            winStack.Children.Add(CreateSettingsRow(CleanText(_L.SystemStartMenuShortcutTitle), CleanText(_L.SystemStartMenuShortcutSub), startMenuShortcutToggle));

            winCard.Child = winStack;
            leftStack.Children.Add(winCard);

            Grid.SetColumn(leftStack, 0);
            cols.Children.Add(leftStack);

            // RIGHT COLUMN: Storage Management, Buffer Control, About Info
            var rightStack = new StackPanel { Orientation = Orientation.Vertical };

            var storageCard = CreateSettingsCard();
            var storageStack = new StackPanel { Orientation = Orientation.Vertical };

            var storageToggle = new RewindToggle(_settings.StorageLimitEnabled);
            storageToggle.CheckedChanged += delegate(bool isChecked) {
                _settings.StorageLimitEnabled = isChecked;
                _settings.Save();
                if (isChecked) _engine.EnforceStorageLimits();
            };
            storageStack.Children.Add(CreateSettingsRow(CleanText(_L.StorageLimitToggle), CleanText(_L.StorageSub), storageToggle));
            storageStack.Children.Add(CreateRowDivider());

            var gbPills = new StackPanel { Orientation = Orientation.Horizontal };
            int[] gbLimits = new int[] { 10, 25, 50, 100 };
            var gbButtons = new List<Button>();
            foreach (var g in gbLimits) {
                int limitVal = g;
                var btn = CreateSegmentButton(limitVal + " GB", _settings.MaxStorageLimitGB == limitVal);
                btn.Click += delegate {
                    _settings.MaxStorageLimitGB = limitVal;
                    _settings.Save();
                    UpdatePillGroup(gbButtons, limitVal + " GB");
                    if (_settings.StorageLimitEnabled) _engine.EnforceStorageLimits();
                };
                gbButtons.Add(btn);
                gbPills.Children.Add(btn);
            }
            storageStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.StorageTitle), CleanText(_L.StorageMaxSizeSub), gbPills));
            storageStack.Children.Add(CreateRowDivider());

            var agePills = new WrapPanel { Orientation = Orientation.Horizontal };
            int[] ageDays = new int[] { 0, 7, 14, 30, 60 };
            var ageButtons = new List<Button>();
            string disabledLabel = CleanText(_L.StorageDisabled);
            foreach (var a in ageDays) {
                int ageVal = a;
                string label = ageVal == 0 ? disabledLabel : string.Format(CleanText(_L.StorageDaysFormat), ageVal);
                var btn = CreateSegmentButton(label, _settings.MaxClipAgeDays == ageVal);
                btn.Margin = new Thickness(0, 0, 5, 4);
                btn.Click += delegate {
                    _settings.MaxClipAgeDays = ageVal;
                    _settings.Save();
                    UpdatePillGroup(ageButtons, label);
                    if (ageVal > 0) _engine.EnforceStorageLimits();
                };
                ageButtons.Add(btn);
                agePills.Children.Add(btn);
            }
            storageStack.Children.Add(CreateStackedSettingBlock(CleanText(_L.StorageAgeTitle), CleanText(_L.StorageAgeSub), agePills));
            storageStack.Children.Add(CreateRowDivider());

            _toggleBufferBtn = CreateSecondaryActionButton(
                (_engine != null && _engine.IsRecording) ? CleanText(_L.TrayPauseBuffer) : CleanText(_L.TrayResumeBuffer),
                null
            );
            _toggleBufferBtn.Click += delegate {
                if (_engine.IsRecording) _engine.Stop(); else _engine.Start();
            };
            storageStack.Children.Add(CreateSettingsRow(CleanText(_L.SystemBufferActivityTitle), CleanText(_L.SystemBufferActivitySub), _toggleBufferBtn));

            storageCard.Child = storageStack;
            rightStack.Children.Add(storageCard);

            // About & Diagnostics Card
            var aboutCard = CreateSettingsCard();
            var aboutStack = new StackPanel { Orientation = Orientation.Vertical };

            aboutStack.Children.Add(CreateSettingsRow(
                CleanText(_L.AboutVersionTitle),
                CleanText(_L.AboutVersionSub),
                new TextBlock { Text = "Rewind v0.2", FontWeight = FontWeights.SemiBold, Foreground = _theme.TextPrimary }
            ));
            aboutStack.Children.Add(CreateRowDivider());

            _aboutGpuText = new TextBlock {
                Text = GetEncoderDisplayName(),
                Foreground = _theme.StatusBadgeFg,
                FontWeight = FontWeights.SemiBold
            };
            aboutStack.Children.Add(CreateSettingsRow(CleanText(_L.AboutGpuTitle), CleanText(_L.AboutGpuSub), _aboutGpuText));
            aboutStack.Children.Add(CreateRowDivider());

            _aboutAudioText = new TextBlock {
                Text = "WASAPI Stereo " + GetAudioSampleRateLabel(),
                Foreground = _theme.TextPrimary
            };
            aboutStack.Children.Add(CreateSettingsRow(CleanText(_L.AboutAudioTitle), CleanText(_L.AboutAudioSub), _aboutAudioText));

            aboutCard.Child = aboutStack;
            rightStack.Children.Add(aboutCard);

            Grid.SetColumn(rightStack, 2);
            cols.Children.Add(rightStack);

            rootStack.Children.Add(cols);
            scroll.Content = rootStack;
            return scroll;
        }

        // ---------------------------------------------------------------------
        // SHARED LAYOUT BUILDERS
        // ---------------------------------------------------------------------
        private Grid CreateTwoColumnGrid() {
            var cols = new Grid();
            cols.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            cols.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(14) });
            cols.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            return cols;
        }

        private FrameworkElement CreateSettingsSectionHeader(string title, string subtitle) {
            var stack = new StackPanel { Margin = new Thickness(0, 0, 0, 12) };
            stack.Children.Add(new TextBlock {
                Text = title,
                FontSize = 15.5,
                FontWeight = FontWeights.SemiBold,
                Foreground = _theme.TextPrimary,
                Margin = new Thickness(0, 0, 0, 2)
            });
            stack.Children.Add(new TextBlock {
                Text = subtitle,
                FontSize = 11.5,
                Foreground = _theme.TextSecondary
            });
            return stack;
        }

        private Border CreateSettingsCard() {
            return new Border {
                Background = _theme.CardBg,
                BorderBrush = _theme.CardBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(14, 10, 14, 10),
                Margin = new Thickness(0, 0, 0, 12)
            };
        }

        private FrameworkElement CreateStackedSettingBlock(string label, string desc, FrameworkElement control) {
            var st = new StackPanel { Orientation = Orientation.Vertical, Margin = new Thickness(0, 5, 0, 6) };
            st.Children.Add(new TextBlock {
                Text = label,
                FontSize = 12.5,
                FontWeight = FontWeights.Medium,
                Foreground = _theme.TextPrimary
            });
            st.Children.Add(new TextBlock {
                Text = desc,
                FontSize = 11,
                Foreground = _theme.TextSecondary,
                Margin = new Thickness(0, 2, 0, 8),
                TextWrapping = TextWrapping.Wrap
            });
            control.HorizontalAlignment = HorizontalAlignment.Left;
            st.Children.Add(control);
            return st;
        }

        private FrameworkElement CreateSettingsRow(string label, string desc, FrameworkElement control) {
            var grid = new Grid { Margin = new Thickness(0, 6, 0, 6) };
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star), MinWidth = 140 });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            var textStack = new StackPanel {
                Orientation = Orientation.Vertical,
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(0, 0, 14, 0)
            };

            textStack.Children.Add(new TextBlock {
                Text = label,
                FontSize = 12.5,
                FontWeight = FontWeights.Medium,
                Foreground = _theme.TextPrimary
            });

            textStack.Children.Add(new TextBlock {
                Text = desc,
                FontSize = 11,
                Foreground = _theme.TextSecondary,
                Margin = new Thickness(0, 2, 0, 0),
                TextWrapping = TextWrapping.Wrap
            });

            Grid.SetColumn(textStack, 0);
            grid.Children.Add(textStack);

            control.VerticalAlignment = VerticalAlignment.Center;
            Grid.SetColumn(control, 1);
            grid.Children.Add(control);

            return grid;
        }

        private FrameworkElement CreateRowDivider() {
            return new Border {
                Height = 1,
                Background = _theme.RowDivider,
                Margin = new Thickness(0, 4, 0, 4)
            };
        }

        private Button CreateSecondaryActionButton(string label, string iconPath, bool filledIcon = false, double iconSize = 13) {
            var btn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Height = 30,
                Background = _theme.ButtonBg,
                BorderBrush = _theme.ButtonBorder,
                BorderThickness = new Thickness(1),
                Foreground = _theme.TextPrimary,
                FontSize = 11.5,
                FontWeight = FontWeights.Medium,
                Padding = new Thickness(11, 0, 11, 0)
            };
            StyleModernButton(btn, 6);

            if (!string.IsNullOrEmpty(iconPath)) {
                var st = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
                Brush iconBrush = filledIcon ? _theme.TextPrimary : _theme.TextSecondary;
                st.Children.Add(Icons.Create(iconPath, iconBrush, iconSize, filledIcon ? 1.5 : 1.75, filledIcon));
                st.Children.Add(new TextBlock {
                    Text = label,
                    Margin = new Thickness(6, 0, 0, 0),
                    VerticalAlignment = VerticalAlignment.Center
                });
                btn.Content = st;
            } else {
                btn.Content = label;
            }

            btn.MouseEnter += delegate { btn.Background = _theme.ButtonHoverBg; };
            btn.MouseLeave += delegate { btn.Background = _theme.ButtonBg; };
            return btn;
        }

        private class SegmentTag {
            public string Key;
            public UIElement Icon;
            public TextBlock Label;
            public bool IsActive;
        }

        private Button CreateSegmentButton(string text, bool isActive) {
            return CreateSegmentButtonWithIcon(null, text, isActive);
        }

        private Button CreateSegmentButtonWithIcon(string iconPath, string text, bool isActive) {
            var btn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Height = 28,
                Padding = new Thickness(10, 0, 10, 0),
                Margin = new Thickness(0, 0, 5, 0),
                FontSize = 11.5,
                BorderThickness = new Thickness(1)
            };
            StyleModernButton(btn, 6);

            var tag = new SegmentTag { Key = text };
            if (!string.IsNullOrEmpty(iconPath)) {
                var stack = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
                var icon = Icons.Create(iconPath, _theme.PillUnselectedFg, 12.5, 1.8);
                var tb = new TextBlock {
                    Text = text,
                    VerticalAlignment = VerticalAlignment.Center,
                    Margin = new Thickness(6, 0, 0, 0)
                };
                stack.Children.Add(icon);
                stack.Children.Add(tb);
                btn.Content = stack;
                tag.Icon = icon;
                tag.Label = tb;
            } else {
                btn.Content = text;
            }
            btn.Tag = tag;

            ApplySegmentStyle(btn, isActive);

            btn.MouseEnter += delegate {
                var st = btn.Tag as SegmentTag;
                if (st != null && !st.IsActive) {
                    btn.Background = _theme.ButtonHoverBg;
                    btn.BorderBrush = _theme.ButtonBorder;
                    if (st.Label != null) st.Label.Foreground = _theme.TextPrimary;
                    else btn.Foreground = _theme.TextPrimary;
                    if (st.Icon != null) Icons.SetBrush(st.Icon, _theme.TextPrimary);
                }
            };
            btn.MouseLeave += delegate {
                var st = btn.Tag as SegmentTag;
                if (st != null && !st.IsActive) {
                    ApplySegmentStyle(btn, false);
                }
            };
            return btn;
        }

        private void ApplySegmentStyle(Button btn, bool isActive) {
            var st = btn.Tag as SegmentTag;
            if (st != null) st.IsActive = isActive;

            if (isActive) {
                btn.Background = _theme.PillSelectedBg;
                btn.BorderBrush = _theme.PillSelectedBorder;
                btn.Foreground = _theme.PillSelectedFg;
                btn.FontWeight = FontWeights.SemiBold;
                if (st != null) {
                    if (st.Label != null) st.Label.Foreground = _theme.PillSelectedFg;
                    if (st.Icon != null) Icons.SetBrush(st.Icon, _theme.PillSelectedFg);
                }
            } else {
                btn.Background = _theme.PillUnselectedBg;
                btn.BorderBrush = _theme.PillUnselectedBorder;
                btn.Foreground = _theme.PillUnselectedFg;
                btn.FontWeight = FontWeights.Normal;
                if (st != null) {
                    if (st.Label != null) st.Label.Foreground = _theme.PillUnselectedFg;
                    if (st.Icon != null) Icons.SetBrush(st.Icon, _theme.PillUnselectedFg);
                }
            }
        }

        private void UpdatePillGroup(List<Button> buttons, string selectedText) {
            foreach (var b in buttons) {
                var st = b.Tag as SegmentTag;
                string key = st != null ? st.Key : (b.Content != null ? b.Content.ToString() : "");
                ApplySegmentStyle(b, key == selectedText);
            }
        }

        // ---------------------------------------------------------------------
        // STATE SYNC HELPERS
        // ---------------------------------------------------------------------
        private void SyncDynamicState() {
            bool isRec = (_engine != null && _engine.IsRecording);
            UpdateRecordingStatusVisuals(isRec);
            UpdateCaptureBarInfo();
            UpdateEncoderDisplays();
        }

        private void UpdateEncoderDisplays() {
            string shortEnc = GetEncoderShortName();
            string fullEnc = GetEncoderDisplayName();
            string audioStr = "WASAPI " + GetAudioSampleRateLabel();
            if (_headerEncoderText != null) _headerEncoderText.Text = shortEnc;
            if (_footerEngineText != null) _footerEngineText.Text = string.Format("{0}  •  {1}  •  {2}", fullEnc, GetCaptureModeLabel(), audioStr);
            if (_videoGpuBadgeText != null) _videoGpuBadgeText.Text = fullEnc;
            if (_aboutGpuText != null) _aboutGpuText.Text = fullEnc;
            if (_aboutAudioText != null) _aboutAudioText.Text = "WASAPI Stereo " + GetAudioSampleRateLabel();
        }

        private void UpdateRecordingStatusVisuals(bool recording) {
            if (_headerStatusPill != null && _headerStatusDot != null && _headerStatusText != null) {
                if (recording) {
                    _headerStatusPill.Background = _theme.AccentRecSoft;
                    _headerStatusPill.BorderBrush = _theme.AccentRecBorder;
                    _headerStatusDot.Fill = _theme.AccentRec;
                    _headerStatusText.Text = "REC";
                    _headerStatusText.Foreground = _theme.StatusBadgeFg;
                } else {
                    _headerStatusPill.Background = _theme.PillUnselectedBg;
                    _headerStatusPill.BorderBrush = _theme.PillUnselectedBorder;
                    _headerStatusDot.Fill = _theme.StatusPausedDot;
                    _headerStatusText.Text = "PAUSED";
                    _headerStatusText.Foreground = _theme.StatusPausedFg;
                }
                _headerStatusPill.ToolTip = recording ? CleanText(_L.TrayPauseBuffer) : CleanText(_L.TrayResumeBuffer);
            }

            if (_deckStatusPill != null && _deckStatusDot != null && _deckStatusText != null) {
                if (recording) {
                    _deckStatusPill.Background = _theme.AccentRecSoft;
                    _deckStatusPill.BorderBrush = _theme.AccentRecBorder;
                    _deckStatusDot.Fill = _theme.AccentRec;
                    _deckStatusText.Text = "LIVE";
                    _deckStatusText.Foreground = _theme.StatusBadgeFg;
                } else {
                    _deckStatusPill.Background = _theme.PillUnselectedBg;
                    _deckStatusPill.BorderBrush = _theme.PillUnselectedBorder;
                    _deckStatusDot.Fill = _theme.StatusPausedDot;
                    _deckStatusText.Text = "PAUSED";
                    _deckStatusText.Foreground = _theme.StatusPausedFg;
                }
            }

            if (_deckStatusSubText != null) {
                _deckStatusSubText.Text = recording ? CleanStatusText(_L.SidebarStatusActive) : CleanStatusText(_L.SidebarStatusPaused);
            }

            if (_deckToggleBufferBtn != null && _deckToggleBufferText != null) {
                var togStack = _deckToggleBufferBtn.Content as StackPanel;
                if (togStack != null) {
                    togStack.Children.Clear();
                    _deckToggleBufferIcon = Icons.Create(recording ? Icons.Pause : Icons.Play, _theme.TextPrimary, 10.5, 1.5, true);
                    _deckToggleBufferText.Text = recording ? CleanText(_L.TrayPauseBuffer) : CleanText(_L.TrayResumeBuffer);
                    togStack.Children.Add(_deckToggleBufferIcon);
                    togStack.Children.Add(_deckToggleBufferText);
                }
            }

            if (_toggleBufferBtn != null) {
                _toggleBufferBtn.Content = recording ? CleanText(_L.TrayPauseBuffer) : CleanText(_L.TrayResumeBuffer);
            }
            if (_trayBufferToggleItem != null) {
                _trayBufferToggleItem.Text = recording ? CleanText(_L.TrayPauseBuffer) : CleanText(_L.TrayResumeBuffer);
            }
            if (_trayStatusItem != null) {
                _trayStatusItem.Text = recording ? CleanStatusText(_L.TrayBufferActive) : CleanStatusText(_L.TrayBufferPaused);
                _trayStatusItem.Tag = recording ? "status_live" : "status_paused";
            }
        }

        private void UpdateCaptureBarInfo() {
            if (_saveReplayBtnText != null && !_isSavingClip) {
                _saveReplayBtnText.Text = string.Format("{0} ({1})", CleanText(_L.HeroButton), _settings.Hotkey);
            }
            if (_saveLongBtn != null && _saveLongBtnText != null) {
                _saveLongBtn.Visibility = _settings.SecondaryHotkeyEnabled ? Visibility.Visible : Visibility.Collapsed;
                _saveLongBtnText.Text = string.Format("{0}  •  {1}s", _settings.SecondaryHotkey, _settings.SecondaryClipDuration);
            }
            if (_statDurVal != null) _statDurVal.Text = _settings.ClipDuration + "s";
            if (_statFpsVal != null) _statFpsVal.Text = _settings.Fps.ToString();
            if (_statBitVal != null) _statBitVal.Text = (_settings.Bitrate ?? "12M").Replace("M", " Mbps");
            if (_statEngineVal != null) _statEngineVal.Text = GetCaptureModeLabel();
            if (_notifyIcon != null) _notifyIcon.Text = string.Format("Rewind [{0}]", _settings.Hotkey);
        }

        // ---------------------------------------------------------------------
        // NUMERIC / TEXT INPUT & ADVANCED MODE CONTROLS
        // ---------------------------------------------------------------------
        private FrameworkElement CreateCompactInput(string currentValue, string suffix, Action<string, TextBox> onCommit, int width, string hint, Action<string, TextBox> onLiveChange = null) {
            var border = new Border {
                Background = _theme.InputBg,
                BorderBrush = _theme.InputBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
                Height = 30,
                Width = width,
                Padding = new Thickness(10, 0, 8, 0),
                VerticalAlignment = VerticalAlignment.Center
            };

            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            if (!string.IsNullOrEmpty(suffix)) {
                grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            }

            var tb = new TextBox {
                Text = currentValue,
                FontSize = 12,
                FontWeight = FontWeights.SemiBold,
                Foreground = _theme.TextPrimary,
                Background = Brushes.Transparent,
                BorderThickness = new Thickness(0),
                VerticalAlignment = VerticalAlignment.Center,
                VerticalContentAlignment = VerticalAlignment.Center,
                CaretBrush = _theme.TextPrimary,
                ToolTip = hint
            };

            tb.GotFocus += delegate {
                border.BorderBrush = _theme.InputFocusBorder;
                tb.SelectAll();
            };
            tb.LostFocus += delegate {
                border.BorderBrush = _theme.InputBorder;
                onCommit(tb.Text, tb);
            };
            tb.TextChanged += delegate {
                if (tb.IsFocused && onLiveChange != null) {
                    onLiveChange(tb.Text, tb);
                }
            };
            tb.KeyDown += delegate(object sender, KeyEventArgs e) {
                if (e.Key == Key.Enter) {
                    border.BorderBrush = _theme.InputBorder;
                    onCommit(tb.Text, tb);
                    Keyboard.ClearFocus();
                    e.Handled = true;
                }
            };

            Grid.SetColumn(tb, 0);
            grid.Children.Add(tb);

            if (!string.IsNullOrEmpty(suffix)) {
                var suffixBlock = new TextBlock {
                    Text = suffix,
                    FontSize = 11,
                    Foreground = _theme.TextSecondary,
                    VerticalAlignment = VerticalAlignment.Center,
                    Margin = new Thickness(4, 0, 0, 0)
                };
                Grid.SetColumn(suffixBlock, 1);
                grid.Children.Add(suffixBlock);
            }

            border.Child = grid;
            return border;
        }

        private void UpdateVideoSettingsControls() {
            if (_durationContainer == null || _fpsContainer == null || _bitrateContainer == null) return;

            if (_settings.AdvancedMode) {
                _durationContainer.Child = CreateCompactInput(
                    _settings.ClipDuration.ToString(),
                    "s",
                    delegate(string val, TextBox box) {
                        int sec;
                        string clean = (val ?? "").ToLower().Replace("sek", "").Replace("s", "").Trim();
                        if (int.TryParse(clean, out sec)) {
                            _settings.ClipDuration = Math.Max(5, Math.Min(600, sec));
                            _settings.Save();
                            UpdateCaptureBarInfo();
                            RestartBufferWithNewSettings();
                        }
                        box.Text = _settings.ClipDuration.ToString();
                    },
                    116,
                    CleanText(_L.CustomDurationHint)
                );

                _fpsContainer.Child = CreateCompactInput(
                    _settings.Fps.ToString(),
                    "FPS",
                    delegate(string val, TextBox box) {
                        int fps;
                        string clean = (val ?? "").ToLower().Replace("fps", "").Trim();
                        if (int.TryParse(clean, out fps)) {
                            _settings.Fps = Math.Max(15, Math.Min(360, fps));
                            _settings.Save();
                            UpdateCaptureBarInfo();
                            RestartBufferWithNewSettings();
                        }
                        box.Text = _settings.Fps.ToString();
                    },
                    116,
                    CleanText(_L.CustomFpsHint)
                );

                _bitrateContainer.Child = CreateCompactInput(
                    _settings.Bitrate.Replace("M", ""),
                    "Mbps",
                    delegate(string val, TextBox box) {
                        int bit;
                        string clean = (val ?? "").ToLower().Replace("mbps", "").Replace("m", "").Trim();
                        if (int.TryParse(clean, out bit)) {
                            _settings.Bitrate = Math.Max(2, Math.Min(150, bit)) + "M";
                            _settings.Save();
                            UpdateCaptureBarInfo();
                            RestartBufferWithNewSettings();
                        }
                        box.Text = _settings.Bitrate.Replace("M", "");
                    },
                    116,
                    CleanText(_L.CustomBitrateHint)
                );
            } else {
                UpdatePillGroup(_durationButtons, _settings.ClipDuration + "s");
                _durationContainer.Child = _durationPillsStack;

                UpdatePillGroup(_fpsButtons, _settings.Fps + " FPS");
                _fpsContainer.Child = _fpsPillsStack;

                UpdatePillGroup(_bitrateButtons, _settings.Bitrate.Replace("M", " Mbps"));
                _bitrateContainer.Child = _bitratePillsStack;
            }
        }

        private void UpdateHotkeyControls() {
            if (_hotkeyContainer == null) return;

            if (_settings.AdvancedMode) {
                _hotkeyContainer.Child = CreateCompactInput(
                    _settings.Hotkey,
                    "",
                    delegate(string val, TextBox box) {
                        string clean = (val ?? "").Trim();
                        uint mod, vk;
                        if (!string.IsNullOrEmpty(clean) && NativeMethods.ParseHotkey(clean, out mod, out vk)) {
                            _settings.Hotkey = clean.ToUpperInvariant();
                            _settings.Save();
                            UpdateCaptureBarInfo();
                            RegisterGlobalHotkey();
                        }
                        box.Text = _settings.Hotkey;
                    },
                    150,
                    CleanText(_L.CustomHotkeyHint)
                );

                if (_secHotkeyContainer != null) {
                    _secHotkeyContainer.Child = CreateCompactInput(
                        _settings.SecondaryHotkey,
                        "",
                        delegate(string val, TextBox box) {
                            string clean = (val ?? "").Trim();
                            uint mod, vk;
                            if (!string.IsNullOrEmpty(clean) && NativeMethods.ParseHotkey(clean, out mod, out vk)) {
                                _settings.SecondaryHotkey = clean.ToUpperInvariant();
                                _settings.Save();
                                UpdateCaptureBarInfo();
                                RegisterGlobalHotkey();
                            }
                            box.Text = _settings.SecondaryHotkey;
                        },
                        150,
                        CleanText(_L.CustomHotkeyHint)
                    );
                }

                if (_secDurationContainer != null) {
                    _secDurationContainer.Child = CreateCompactInput(
                        _settings.SecondaryClipDuration.ToString(),
                        "s",
                        delegate(string val, TextBox box) {
                            int sec;
                            string clean = (val ?? "").ToLower().Replace("sek", "").Replace("s", "").Trim();
                            if (int.TryParse(clean, out sec)) {
                                _settings.SecondaryClipDuration = Math.Max(5, Math.Min(600, sec));
                                _settings.Save();
                                UpdateCaptureBarInfo();
                                RestartBufferWithNewSettings();
                            }
                            box.Text = _settings.SecondaryClipDuration.ToString();
                        },
                        116,
                        CleanText(_L.CustomDurationHint)
                    );
                }
            } else {
                UpdatePillGroup(_hotkeyButtons, _settings.Hotkey);
                _hotkeyContainer.Child = _hotkeyPillsStack;

                if (_secHotkeyContainer != null) {
                    UpdatePillGroup(_secHotkeyButtons, _settings.SecondaryHotkey);
                    _secHotkeyContainer.Child = _secHotkeyPillsStack;
                }
                if (_secDurationContainer != null) {
                    UpdatePillGroup(_secDurationButtons, _settings.SecondaryClipDuration + "s");
                    _secDurationContainer.Child = _secDurationPillsStack;
                }
            }
        }

        private void UpdateAudioSettingsControls() {
            if (_sysVolContainer == null || _micVolContainer == null) return;

            if (_settings.AdvancedMode) {
                Action<string, TextBox> applySys = delegate(string val, TextBox box) {
                    int vol;
                    string clean = (val ?? "").ToLower().Replace("%", "").Trim();
                    if (int.TryParse(clean, out vol)) {
                        _settings.SystemVolumePercent = Math.Max(0, Math.Min(1000, vol));
                        _settings.Save();
                        _engine.UpdateAudioVolumes(_settings.SystemVolumePercent, _settings.MicVolumePercent);
                    }
                };

                Action<string, TextBox> applyMic = delegate(string val, TextBox box) {
                    int vol;
                    string clean = (val ?? "").ToLower().Replace("%", "").Trim();
                    if (int.TryParse(clean, out vol)) {
                        _settings.MicVolumePercent = Math.Max(0, Math.Min(1000, vol));
                        _settings.Save();
                        _engine.UpdateAudioVolumes(_settings.SystemVolumePercent, _settings.MicVolumePercent);
                    }
                };

                _sysVolContainer.Child = CreateCompactInput(
                    _settings.SystemVolumePercent.ToString(),
                    "%",
                    delegate(string val, TextBox box) {
                        applySys(val, box);
                        box.Text = _settings.SystemVolumePercent.ToString();
                    },
                    116,
                    CleanText(_L.CustomVolumeHint),
                    applySys
                );

                _micVolContainer.Child = CreateCompactInput(
                    _settings.MicVolumePercent.ToString(),
                    "%",
                    delegate(string val, TextBox box) {
                        applyMic(val, box);
                        box.Text = _settings.MicVolumePercent.ToString();
                    },
                    116,
                    CleanText(_L.CustomVolumeHint),
                    applyMic
                );
            } else {
                _isUpdatingAudioSliders = true;
                try {
                    if (_sysVolSlider != null && _sysVolLabel != null) {
                        _sysVolSlider.Value = Math.Min(150, _settings.SystemVolumePercent);
                        _sysVolLabel.Text = _settings.SystemVolumePercent + "%";
                    }
                    if (_micVolSlider != null && _micVolLabel != null) {
                        _micVolSlider.Value = Math.Min(150, _settings.MicVolumePercent);
                        _micVolLabel.Text = _settings.MicVolumePercent + "%";
                    }
                } finally {
                    _isUpdatingAudioSliders = false;
                }
                _sysVolContainer.Child = _sysVolBox;
                _micVolContainer.Child = _micVolBox;
            }
        }

        // ---------------------------------------------------------------------
        // SHARED POPUP DROPDOWN BUILDER (SCREEN / MIC / LANGUAGE)
        // ---------------------------------------------------------------------
        private class DropdownItem {
            public string Label;
            public bool IsSelected;
            public Action OnSelect;
        }

        private FrameworkElement CreateDropdownSelector(
            string initialLabel,
            out TextBlock labelOut,
            int minWidth,
            Func<List<DropdownItem>> itemsProvider,
            string leadingIconPath = null
        ) {
            var grid = new Grid();

            var selectBtn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Height = 30,
                MinWidth = minWidth,
                Background = _theme.InputBg,
                BorderBrush = _theme.InputBorder,
                BorderThickness = new Thickness(1),
                Padding = new Thickness(10, 0, 10, 0),
                HorizontalContentAlignment = HorizontalAlignment.Stretch
            };
            StyleModernButton(selectBtn, 6);

            var btnContent = new Grid();
            int textCol = 0;
            if (!string.IsNullOrEmpty(leadingIconPath)) {
                btnContent.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                textCol = 1;
            }
            btnContent.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            btnContent.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            if (!string.IsNullOrEmpty(leadingIconPath)) {
                var leadIcon = Icons.Create(leadingIconPath, _theme.TextSecondary, 13, 1.75);
                leadIcon.Margin = new Thickness(0, 0, 7, 0);
                Grid.SetColumn(leadIcon, 0);
                btnContent.Children.Add(leadIcon);
            }

            labelOut = new TextBlock {
                Text = initialLabel,
                FontSize = 12,
                Foreground = _theme.TextPrimary,
                VerticalAlignment = VerticalAlignment.Center,
                TextTrimming = TextTrimming.CharacterEllipsis,
                MaxWidth = minWidth - 42
            };
            Grid.SetColumn(labelOut, textCol);
            btnContent.Children.Add(labelOut);

            var chevron = Icons.Create(Icons.ChevronDown, _theme.TextSecondary, 12, 1.8);
            chevron.Margin = new Thickness(8, 0, 0, 0);
            Grid.SetColumn(chevron, textCol + 1);
            btnContent.Children.Add(chevron);

            selectBtn.Content = btnContent;

            var popup = new Popup {
                PlacementTarget = selectBtn,
                Placement = PlacementMode.Bottom,
                StaysOpen = false,
                AllowsTransparency = true,
                PopupAnimation = PopupAnimation.Fade
            };

            var popupBorder = new Border {
                Background = _theme.CardBg,
                BorderBrush = _theme.CardBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8),
                Padding = new Thickness(4),
                Margin = new Thickness(0, 4, 0, 0),
                MinWidth = minWidth + 16
            };

            var itemsStack = new StackPanel { Orientation = Orientation.Vertical };

            selectBtn.Click += delegate {
                itemsStack.Children.Clear();
                var items = itemsProvider();
                foreach (var item in items) {
                    var current = item;
                    var itemBtn = new Button {
                        Cursor = System.Windows.Input.Cursors.Hand,
                        Height = 30,
                        Background = current.IsSelected ? _theme.AccentSlateSoft : Brushes.Transparent,
                        BorderThickness = new Thickness(0),
                        Padding = new Thickness(8, 0, 8, 0),
                        HorizontalContentAlignment = HorizontalAlignment.Stretch
                    };
                    StyleModernButton(itemBtn, 5);

                    var itemGrid = new Grid();
                    itemGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(20) });
                    itemGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

                    if (current.IsSelected) {
                        var checkIcon = Icons.Create(Icons.Check, _theme.AccentSlate, 12, 2.2);
                        Grid.SetColumn(checkIcon, 0);
                        itemGrid.Children.Add(checkIcon);
                    }

                    var nameTb = new TextBlock {
                        Text = current.Label,
                        FontSize = 12,
                        Foreground = current.IsSelected ? _theme.TextPrimary : _theme.TextSecondary,
                        FontWeight = current.IsSelected ? FontWeights.Medium : FontWeights.Normal,
                        VerticalAlignment = VerticalAlignment.Center,
                        TextTrimming = TextTrimming.CharacterEllipsis
                    };
                    Grid.SetColumn(nameTb, 1);
                    itemGrid.Children.Add(nameTb);

                    itemBtn.Content = itemGrid;

                    itemBtn.MouseEnter += delegate {
                        itemBtn.Background = _theme.RowHoverBg;
                        nameTb.Foreground = _theme.TextPrimary;
                    };
                    itemBtn.MouseLeave += delegate {
                        itemBtn.Background = current.IsSelected ? _theme.AccentSlateSoft : Brushes.Transparent;
                        nameTb.Foreground = current.IsSelected ? _theme.TextPrimary : _theme.TextSecondary;
                    };
                    itemBtn.Click += delegate {
                        popup.IsOpen = false;
                        if (current.OnSelect != null) current.OnSelect();
                    };

                    itemsStack.Children.Add(itemBtn);
                }

                popup.IsOpen = !popup.IsOpen;
            };

            popupBorder.Child = itemsStack;
            popup.Child = popupBorder;

            grid.Children.Add(selectBtn);
            grid.Children.Add(popup);
            return grid;
        }

        private FrameworkElement CreateScreenSelector() {
            TextBlock label;
            var el = CreateDropdownSelector(
                GetSelectedScreenFriendlyName(),
                out label,
                250,
                delegate {
                    var list = new List<DropdownItem>();
                    var screens = Screen.AllScreens;
                    for (int i = 0; i < screens.Length; i++) {
                        int idx = i;
                        var s = screens[i];
                        list.Add(new DropdownItem {
                            Label = FormatScreenLabel(s, idx),
                            IsSelected = IsScreenSelected(s, idx),
                            OnSelect = delegate {
                                _settings.SelectedDisplayIndex = idx;
                                _settings.SelectedDisplayDevice = s.DeviceName;
                                _settings.Save();
                                _screenDropdownText.Text = FormatScreenLabel(s, idx);
                                RestartBufferWithNewSettings();
                            }
                        });
                    }
                    return list;
                }
            );
            _screenDropdownText = label;
            return el;
        }

        private string FormatScreenLabel(Screen s, int index) {
            string primaryBadge = s.Primary ? (" (" + CleanText(_L.ScreenPrimaryBadge) + ")") : "";
            return string.Format("{0} {1}: {2}x{3}{4}", CleanText(_L.ScreenLabel), index + 1, s.Bounds.Width, s.Bounds.Height, primaryBadge);
        }

        private string GetSelectedScreenFriendlyName() {
            try {
                var screens = Screen.AllScreens;
                if (screens != null && screens.Length > 0) {
                    for (int i = 0; i < screens.Length; i++) {
                        if (IsScreenSelected(screens[i], i)) {
                            return FormatScreenLabel(screens[i], i);
                        }
                    }
                    return FormatScreenLabel(screens[0], 0);
                }
            } catch { }
            return CleanText(_L.ScreenPrimaryDefault);
        }

        private bool IsScreenSelected(Screen s, int index) {
            if (!string.IsNullOrEmpty(_settings.SelectedDisplayDevice)) {
                return string.Equals(s.DeviceName, _settings.SelectedDisplayDevice, StringComparison.OrdinalIgnoreCase);
            }
            return _settings.SelectedDisplayIndex == index || (s.Primary && _settings.SelectedDisplayIndex <= 0);
        }

        private FrameworkElement CreateMicSelector() {
            TextBlock label;
            var el = CreateDropdownSelector(
                GetSelectedMicFriendlyName(),
                out label,
                250,
                delegate {
                    var list = new List<DropdownItem>();
                    var devices = WasapiLoopbackServer.GetMicrophoneDevices();
                    foreach (var device in devices) {
                        var d = device;
                        list.Add(new DropdownItem {
                            Label = d.Name,
                            IsSelected = (d.Id == _settings.SelectedMicId),
                            OnSelect = delegate {
                                _settings.SelectedMicId = d.Id;
                                _settings.Save();
                                _micDropdownText.Text = d.Name;
                                RestartBufferWithNewSettings();
                            }
                        });
                    }
                    return list;
                }
            );
            _micDropdownText = label;
            return el;
        }

        private string GetSelectedMicFriendlyName() {
            try {
                var devices = WasapiLoopbackServer.GetMicrophoneDevices();
                foreach (var d in devices) {
                    if (d.Id == _settings.SelectedMicId) return d.Name;
                }
            } catch { }
            return CleanText(_L.AudioMicDefault);
        }

        private FrameworkElement CreateLanguageSelector() {
            TextBlock label;
            string currentLangName = GetSelectedLanguageFriendlyName();
            var el = CreateDropdownSelector(
                currentLangName,
                out label,
                168,
                delegate {
                    var list = new List<DropdownItem>();
                    foreach (var kv in AppLocalization.AvailableLanguages) {
                        string code = kv.Key;
                        string name = CleanText(kv.Value);
                        list.Add(new DropdownItem {
                            Label = name,
                            IsSelected = string.Equals(_settings.Language, code, StringComparison.OrdinalIgnoreCase),
                            OnSelect = delegate {
                                SwitchLanguage(code);
                            }
                        });
                    }
                    return list;
                },
                Icons.Globe
            );
            _langDropdownText = label;
            return el;
        }

        private string GetSelectedLanguageFriendlyName() {
            try {
                foreach (var kv in AppLocalization.AvailableLanguages) {
                    if (string.Equals(kv.Key, _settings.Language, StringComparison.OrdinalIgnoreCase)) {
                        return CleanText(kv.Value);
                    }
                }
            } catch { }
            return "Polski";
        }

        // ---------------------------------------------------------------------
        // TASKBAR TRAY MENU SETUP
        // ---------------------------------------------------------------------
        private void InitTrayIcon() {
            if (_notifyIcon != null) {
                try {
                    _notifyIcon.Visible = false;
                    _notifyIcon.Dispose();
                } catch { }
                _notifyIcon = null;
            }

            _notifyIcon = new NotifyIcon {
                Text = string.Format("Rewind [{0}]", _settings.Hotkey),
                Icon = LoadAppIcon(),
                Visible = true
            };

            var menu = new ContextMenuStrip {
                ShowImageMargin = false,
                ShowCheckMargin = false,
                Renderer = new RewindTrayRenderer(),
                Padding = new System.Windows.Forms.Padding(4),
                BackColor = System.Drawing.Color.FromArgb(19, 23, 34),
                Font = new Font("Segoe UI Variable Text", 9.5f, System.Drawing.FontStyle.Regular)
            };

            var header = new ToolStripMenuItem(CleanText(_L.TrayHeader)) {
                Tag = "header",
                Enabled = false,
                Font = new Font("Segoe UI Variable Text", 9.5f, System.Drawing.FontStyle.Bold)
            };
            menu.Items.Add(header);

            bool isRec = (_engine != null && _engine.IsRecording);
            _trayStatusItem = new ToolStripMenuItem(isRec ? CleanStatusText(_L.TrayBufferActive) : CleanStatusText(_L.TrayBufferPaused)) {
                Tag = isRec ? "status_live" : "status_paused",
                Enabled = false,
                Font = new Font("Segoe UI Variable Text", 8.5f, System.Drawing.FontStyle.Regular)
            };
            menu.Items.Add(_trayStatusItem);

            menu.Items.Add(new ToolStripSeparator());

            var clipItem = new ToolStripMenuItem(CleanText(_L.TraySaveClip), null, delegate {
                _engine.SaveClip();
            }) {
                ShortcutKeyDisplayString = _settings.Hotkey,
                Font = new Font("Segoe UI Variable Text", 9.5f, System.Drawing.FontStyle.Bold)
            };
            menu.Items.Add(clipItem);

            _trayBufferToggleItem = new ToolStripMenuItem(isRec ? CleanText(_L.TrayPauseBuffer) : CleanText(_L.TrayResumeBuffer), null, delegate {
                if (_engine.IsRecording) _engine.Stop(); else _engine.Start();
            });
            menu.Items.Add(_trayBufferToggleItem);

            menu.Items.Add(new ToolStripSeparator());

            var settingsItem = new ToolStripMenuItem(CleanText(_L.TraySettings), null, delegate {
                ShowAndActivate();
            });
            menu.Items.Add(settingsItem);

            var folderItem = new ToolStripMenuItem(CleanText(_L.TrayOpenFolder), null, delegate {
                OpenClipsFolder();
            });
            menu.Items.Add(folderItem);

            menu.Items.Add(new ToolStripSeparator());

            var exitItem = new ToolStripMenuItem(CleanText(_L.TrayExit), null, delegate {
                _isExiting = true;
                try {
                    Microsoft.Win32.SystemEvents.SessionSwitch -= OnSessionSwitch;
                    Microsoft.Win32.SystemEvents.PowerModeChanged -= OnPowerModeChanged;
                    Microsoft.Win32.SystemEvents.DisplaySettingsChanged -= OnDisplaySettingsChanged;
                } catch { }
                _engine.Dispose();
                _notifyIcon.Visible = false;
                _notifyIcon.Dispose();
                Application.Current.Shutdown();
            }) {
                Tag = "exit"
            };
            menu.Items.Add(exitItem);

            _notifyIcon.ContextMenuStrip = menu;

            _notifyIcon.MouseClick += delegate(object sender, System.Windows.Forms.MouseEventArgs e) {
                if (e.Button == MouseButtons.Left) {
                    ToggleWindowVisibility();
                }
            };
        }

        public void ShowAndActivate() {
            Show();
            WindowState = WindowState.Normal;
            Activate();
            if (_hwnd != IntPtr.Zero) {
                NativeMethods.SetForegroundWindow(_hwnd);
            }
        }

        public void ToggleWindowVisibility() {
            if (IsVisible && WindowState != WindowState.Minimized) {
                Hide();
            } else {
                ShowAndActivate();
            }
        }

        public void InitializeSystemIntegration(bool startMinimized) {
            var helper = new WindowInteropHelper(this);
            helper.EnsureHandle();
            _hwnd = helper.Handle;

            NativeMethods.ApplyModernDwmAttributes(_hwnd, _theme.IsDark);

            _hwndSource = HwndSource.FromHwnd(_hwnd);
            if (_hwndSource != null) {
                _hwndSource.AddHook(HwndHook);
            }

            RegisterGlobalHotkey();
            RefreshClipsList();

            try {
                Microsoft.Win32.SystemEvents.SessionSwitch += OnSessionSwitch;
                Microsoft.Win32.SystemEvents.PowerModeChanged += OnPowerModeChanged;
                Microsoft.Win32.SystemEvents.DisplaySettingsChanged += OnDisplaySettingsChanged;
            } catch { }

            if (_settings.BufferActive) {
                _engine.Start();
            }

            if (!startMinimized) {
                ShowAndActivate();
            } else {
                WindowState = WindowState.Minimized;
                Hide();
                if (_notifyIcon != null) {
                    _notifyIcon.ShowBalloonTip(
                        2500,
                        CleanText(_L.BalloonTitle),
                        string.Format(CleanText(_L.BalloonSub), _settings.Hotkey),
                        ToolTipIcon.Info
                    );
                }
            }
        }

        private void RegisterGlobalHotkey() {
            if (_hwnd == IntPtr.Zero) return;
            NativeMethods.UnregisterHotKey(_hwnd, NativeMethods.HOTKEY_ID);
            NativeMethods.UnregisterHotKey(_hwnd, NativeMethods.HOTKEY_SECONDARY_ID);

            string errTitle = CleanText(_L.HotkeyRegisterErrorTitle);
            string errFormat = CleanText(_L.HotkeyRegisterErrorFormat);

            uint mod, vk;
            if (NativeMethods.ParseHotkey(_settings.Hotkey, out mod, out vk)) {
                bool regOk = NativeMethods.RegisterHotKey(_hwnd, NativeMethods.HOTKEY_ID, mod, vk);
                if (!regOk && _notifyIcon != null) {
                    _notifyIcon.ShowBalloonTip(3500, errTitle, string.Format(errFormat, _settings.Hotkey), ToolTipIcon.Warning);
                }
            }

            if (_settings.SecondaryHotkeyEnabled && !string.IsNullOrEmpty(_settings.SecondaryHotkey)) {
                uint mod2, vk2;
                if (NativeMethods.ParseHotkey(_settings.SecondaryHotkey, out mod2, out vk2)) {
                    bool secOk = NativeMethods.RegisterHotKey(_hwnd, NativeMethods.HOTKEY_SECONDARY_ID, mod2, vk2);
                    if (!secOk && _notifyIcon != null) {
                        _notifyIcon.ShowBalloonTip(3500, errTitle, string.Format(errFormat, _settings.SecondaryHotkey), ToolTipIcon.Warning);
                    }
                }
            }

            if (_notifyIcon != null) {
                _notifyIcon.Text = string.Format("Rewind [{0}]", _settings.Hotkey);
            }
        }

        private IntPtr HwndHook(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled) {
            if (msg == WM_SHOWME && WM_SHOWME != 0) {
                ShowAndActivate();
                handled = true;
                return IntPtr.Zero;
            }
            if (msg == NativeMethods.WM_HOTKEY) {
                int id = wParam.ToInt32();
                if (id == NativeMethods.HOTKEY_ID) {
                    _engine.SaveClip(_settings.ClipDuration);
                    handled = true;
                } else if (id == NativeMethods.HOTKEY_SECONDARY_ID) {
                    _engine.SaveClip(_settings.SecondaryClipDuration);
                    handled = true;
                }
            }
            return IntPtr.Zero;
        }

        private void OnSessionSwitch(object sender, Microsoft.Win32.SessionSwitchEventArgs e) {
            if (e.Reason == Microsoft.Win32.SessionSwitchReason.SessionLock) _engine.OnSessionLock();
            else if (e.Reason == Microsoft.Win32.SessionSwitchReason.SessionUnlock) _engine.OnSessionUnlock();
        }

        private void OnPowerModeChanged(object sender, Microsoft.Win32.PowerModeChangedEventArgs e) {
            if (e.Mode == Microsoft.Win32.PowerModes.Suspend) _engine.OnSessionLock();
            else if (e.Mode == Microsoft.Win32.PowerModes.Resume) _engine.OnSessionUnlock();
        }

        private void OnDisplaySettingsChanged(object sender, EventArgs e) {
            _engine.OnDisplayChanged();
        }

        private void OnWindowClosing(object sender, System.ComponentModel.CancelEventArgs e) {
            if (!_isExiting) {
                e.Cancel = true;
                Hide();
                if (_notifyIcon != null) {
                    _notifyIcon.ShowBalloonTip(
                        2000,
                        CleanText(_L.BalloonTitle),
                        string.Format(CleanText(_L.BalloonSub), _settings.Hotkey),
                        ToolTipIcon.Info
                    );
                }
            }
        }

        private void OnWindowKeyDown(object sender, KeyEventArgs e) {
            bool isTypingInTextBox = Keyboard.FocusedElement is TextBox;

            if (e.Key == Key.Escape) {
                if (isTypingInTextBox) {
                    Keyboard.ClearFocus();
                    e.Handled = true;
                    return;
                }
                Hide();
                e.Handled = true;
                return;
            }

            if (isTypingInTextBox) return;

            Key actualKey = (e.Key == Key.System ? e.SystemKey : e.Key);
            uint currentVk = (uint)KeyInterop.VirtualKeyFromKey(actualKey);
            uint currentMod = NativeMethods.MOD_NONE;
            if ((Keyboard.Modifiers & ModifierKeys.Alt) != 0) currentMod |= NativeMethods.MOD_ALT;
            if ((Keyboard.Modifiers & ModifierKeys.Control) != 0) currentMod |= NativeMethods.MOD_CONTROL;
            if ((Keyboard.Modifiers & ModifierKeys.Shift) != 0) currentMod |= NativeMethods.MOD_SHIFT;
            if ((Keyboard.Modifiers & ModifierKeys.Windows) != 0) currentMod |= NativeMethods.MOD_WIN;

            uint mod, vk;
            if (NativeMethods.ParseHotkey(_settings.Hotkey, out mod, out vk)) {
                if (currentVk == vk && currentMod == mod) {
                    _engine.SaveClip(_settings.ClipDuration);
                    e.Handled = true;
                    return;
                }
            }

            if (_settings.SecondaryHotkeyEnabled && !string.IsNullOrEmpty(_settings.SecondaryHotkey)) {
                if (NativeMethods.ParseHotkey(_settings.SecondaryHotkey, out mod, out vk)) {
                    if (currentVk == vk && currentMod == mod) {
                        _engine.SaveClip(_settings.SecondaryClipDuration);
                        e.Handled = true;
                        return;
                    }
                }
            }
        }

        private void HookEngineEvents() {
            _engine.StatusChanged += delegate(bool recording, string text) {
                Dispatcher.Invoke(new Action(delegate {
                    UpdateRecordingStatusVisuals(recording);
                    UpdateCaptureBarInfo();
                    UpdateEncoderDisplays();
                }));
            };

            _engine.ClipSaving += delegate(int dur) {
                Dispatcher.Invoke(new Action(delegate {
                    _isSavingClip = true;
                    if (_saveReplayBtn != null && _saveReplayBtnText != null) {
                        _saveReplayBtn.IsEnabled = false;
                        _saveReplayBtn.Opacity = 0.72;
                        _saveReplayBtnText.Text = CleanText(_L.ClipsSavingBtn);
                    }
                    if (_toastBanner != null && _toastText != null && _toastOpenBtn != null) {
                        _toastBanner.Background = _theme.AccentSlateSoft;
                        _toastBanner.BorderBrush = _theme.InputFocusBorder;
                        _toastIconHost.Child = Icons.CreateRecordGlyph(_theme.AccentSlate, _theme.AccentSlate, 13);
                        _toastText.Foreground = _theme.TextPrimary;
                        _toastText.Text = string.Format(CleanText(_L.ClipsSavingStatus), dur);
                        _toastOpenBtn.Visibility = Visibility.Collapsed;
                        _toastBanner.Visibility = Visibility.Visible;
                    }
                }));
            };

            _engine.ClipSaved += delegate(string path, int duration) {
                Dispatcher.Invoke(new Action(delegate {
                    _isSavingClip = false;
                    if (_saveReplayBtn != null) {
                        _saveReplayBtn.IsEnabled = true;
                        _saveReplayBtn.Opacity = 1.0;
                        UpdateCaptureBarInfo();
                    }
                    _lastSavedClipPath = path;
                    _selectedClipPath = path;
                    RefreshClipsList();

                    string fileName = Path.GetFileName(path);
                    if (_toastBanner != null && _toastText != null && _toastOpenBtn != null) {
                        _toastBanner.Background = _theme.StatusBadgeBg;
                        _toastBanner.BorderBrush = _theme.StatusBadgeBorder;
                        _toastIconHost.Child = Icons.Create(Icons.Check, _theme.StatusLiveDot, 14, 2.0);
                        _toastText.Foreground = _theme.StatusBadgeFg;
                        _toastText.Text = string.Format("{0}: {1} ({2}s)", CleanText(_L.ClipsTitle), fileName, duration);
                        _toastOpenBtn.Visibility = Visibility.Visible;
                        _toastBanner.Visibility = Visibility.Visible;
                    }

                    if (_settings.ShowNotification) {
                        HudNotificationWindow.ShowToast(fileName, duration, path, _theme, _L);
                    }

                    if (_notifyIcon != null) {
                        _notifyIcon.ShowBalloonTip(
                            3000,
                            string.Format(CleanText(_L.HudTitleFormat), duration),
                            string.Format("{0} ({1}s)", fileName, duration),
                            ToolTipIcon.Info
                        );
                    }
                }));
            };

            _engine.ErrorOccurred += delegate(string error) {
                Dispatcher.Invoke(new Action(delegate {
                    _isSavingClip = false;
                    if (_saveReplayBtn != null) {
                        _saveReplayBtn.IsEnabled = true;
                        _saveReplayBtn.Opacity = 1.0;
                        UpdateCaptureBarInfo();
                    }
                    if (_toastBanner != null) {
                        _toastBanner.Visibility = Visibility.Collapsed;
                    }
                    if (_notifyIcon != null) {
                        _notifyIcon.ShowBalloonTip(3000, "Rewind", error, ToolTipIcon.Warning);
                    }
                }));
            };
        }

        private void RestartBufferWithNewSettings() {
            ThreadPool.QueueUserWorkItem(delegate {
                if (_engine.IsRecording) {
                    _engine.Stop();
                    _engine.Start();
                }
            });
        }

        // ---------------------------------------------------------------------
        // CLIPS LIST, THUMBNAIL CACHE & INSPECTOR SELECTION
        // ---------------------------------------------------------------------
        public void RefreshClipsList() {
            int renderGen = ++_clipsRenderGeneration;

            string clipsDir = _settings.ClipsFolder;
            if (!Directory.Exists(clipsDir)) {
                try { Directory.CreateDirectory(clipsDir); } catch { }
            }

            FileInfo[] allFiles = new FileInfo[0];
            try {
                if (Directory.Exists(clipsDir)) {
                    var dir = new DirectoryInfo(clipsDir);
                    allFiles = dir.GetFiles("*.mp4");
                }
            } catch { }

            long totalBytes = 0;
            for (int i = 0; i < allFiles.Length; i++) {
                totalBytes += allFiles[i].Length;
            }
            double totalMb = totalBytes / (1024.0 * 1024.0);

            string query = (_clipsSearchQuery ?? "").Trim();
            IEnumerable<FileInfo> queryEnum = allFiles.OrderByDescending(f => f.LastWriteTime);
            if (!string.IsNullOrEmpty(query)) {
                queryEnum = queryEnum.Where(f => f.Name.IndexOf(query, StringComparison.OrdinalIgnoreCase) >= 0);
            }

            var filteredList = queryEnum.ToList();
            int matchedCount = filteredList.Count;
            var visibleFiles = filteredList.Take(50).ToList();

            if (_clipsStatsText != null) {
                string sizeStr = totalMb >= 1024.0
                    ? string.Format("{0:0.2} GB", totalMb / 1024.0)
                    : string.Format("{0:0.1} MB", totalMb);
                if (!string.IsNullOrEmpty(query)) {
                    _clipsStatsText.Text = string.Format("{0} / {1}  •  {2}", matchedCount, allFiles.Length, sizeStr);
                } else {
                    _clipsStatsText.Text = string.Format("{0}  •  {1}", allFiles.Length, sizeStr);
                }
            }

            if (_clipsListPanel == null) return;
            _clipsListPanel.Children.Clear();
            _clipRowBorders.Clear();

            if (visibleFiles.Count == 0) {
                if (_emptyNotice != null) {
                    _emptyNotice.Text = string.IsNullOrEmpty(query)
                        ? string.Format(CleanText(_L.ClipsEmpty), _settings.Hotkey)
                        : LText("Brak pasujących klipów.", "No matching clips.", "Keine passenden Clips.", "Sin clips coincidentes.", "Aucun clip correspondant.", "Немає відповідних кліпів.");
                    _emptyNotice.Visibility = Visibility.Visible;
                }
                RefreshInspector();
                return;
            }
            if (_emptyNotice != null) _emptyNotice.Visibility = Visibility.Collapsed;

            bool selectionStillExists = !string.IsNullOrEmpty(_selectedClipPath) &&
                visibleFiles.Any(f => string.Equals(f.FullName, _selectedClipPath, StringComparison.OrdinalIgnoreCase));
            if (!selectionStillExists && visibleFiles.Count > 0) {
                _selectedClipPath = visibleFiles[0].FullName;
            }

            foreach (var f in visibleFiles) {
                var row = CreateClipItemRow(f, renderGen);
                _clipRowBorders.Add(row);
                _clipsListPanel.Children.Add(row);
            }
            RefreshInspector();
        }

        private void ApplyClipRowSelectionStyles() {
            foreach (var row in _clipRowBorders) {
                string path = row.Tag as string;
                bool isSel = !string.IsNullOrEmpty(_selectedClipPath) && string.Equals(path, _selectedClipPath, StringComparison.OrdinalIgnoreCase);
                row.Background = isSel ? _theme.RowHoverBg : _theme.CardBg;
                row.BorderBrush = isSel ? _theme.AccentRecBorder : _theme.CardBorder;
            }
        }

        private Border CreateClipItemRow(FileInfo file, int renderGen) {
            bool isSel = !string.IsNullOrEmpty(_selectedClipPath) && string.Equals(file.FullName, _selectedClipPath, StringComparison.OrdinalIgnoreCase);

            var card = new Border {
                Tag = file.FullName,
                Background = isSel ? _theme.RowHoverBg : _theme.CardBg,
                BorderBrush = isSel ? _theme.AccentRecBorder : _theme.CardBorder,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(7),
                Padding = new Thickness(8, 7, 10, 7),
                Margin = new Thickness(0, 0, 0, 6),
                Focusable = true,
                Cursor = System.Windows.Input.Cursors.Hand
            };

            card.MouseEnter += delegate {
                card.Background = _theme.RowHoverBg;
                bool currentSel = !string.IsNullOrEmpty(_selectedClipPath) && string.Equals(file.FullName, _selectedClipPath, StringComparison.OrdinalIgnoreCase);
                card.BorderBrush = currentSel ? _theme.AccentRecBorder : _theme.ButtonBorder;
            };
            card.MouseLeave += delegate {
                bool currentSel = !string.IsNullOrEmpty(_selectedClipPath) && string.Equals(file.FullName, _selectedClipPath, StringComparison.OrdinalIgnoreCase);
                card.Background = currentSel ? _theme.RowHoverBg : _theme.CardBg;
                card.BorderBrush = currentSel ? _theme.AccentRecBorder : _theme.CardBorder;
            };

            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

            // 16:9 Clip Thumbnail Box with Play Overlay
            var thumbGrid = new Grid();
            var fallbackIcon = Icons.Create(Icons.Video, _theme.TextMuted, 18, 1.6);
            fallbackIcon.HorizontalAlignment = HorizontalAlignment.Center;
            fallbackIcon.VerticalAlignment = VerticalAlignment.Center;
            thumbGrid.Children.Add(fallbackIcon);

            var thumbImg = new System.Windows.Controls.Image {
                Stretch = System.Windows.Media.Stretch.UniformToFill,
                Visibility = Visibility.Collapsed
            };
            RenderOptions.SetBitmapScalingMode(thumbImg, BitmapScalingMode.HighQuality);
            thumbGrid.Children.Add(thumbImg);

            var playOverlay = new Border {
                Width = 26,
                Height = 26,
                CornerRadius = new CornerRadius(13),
                Background = new SolidColorBrush(Color.FromArgb(170, 10, 17, 34)),
                BorderBrush = new SolidColorBrush(Color.FromArgb(170, 255, 255, 255)),
                BorderThickness = new Thickness(1),
                HorizontalAlignment = HorizontalAlignment.Center,
                VerticalAlignment = VerticalAlignment.Center,
                Child = Icons.Create(Icons.Play, Brushes.White, 10, 1.5, true)
            };
            thumbGrid.Children.Add(playOverlay);

            var thumbBox = new Border {
                Width = 96,
                Height = 54,
                CornerRadius = new CornerRadius(5),
                ClipToBounds = true,
                Background = _theme.InputBg,
                BorderBrush = _theme.ButtonBorder,
                BorderThickness = new Thickness(1),
                Margin = new Thickness(0, 0, 12, 0),
                Cursor = System.Windows.Input.Cursors.Hand,
                ToolTip = CleanText(_L.ClipsPlay),
                Child = thumbGrid
            };
            thumbBox.MouseEnter += delegate {
                playOverlay.Background = _theme.AccentRec;
                playOverlay.BorderBrush = Brushes.White;
                thumbBox.BorderBrush = _theme.AccentSlate;
            };
            thumbBox.MouseLeave += delegate {
                playOverlay.Background = new SolidColorBrush(Color.FromArgb(170, 10, 17, 34));
                playOverlay.BorderBrush = new SolidColorBrush(Color.FromArgb(170, 255, 255, 255));
                thumbBox.BorderBrush = _theme.ButtonBorder;
            };
            thumbBox.MouseLeftButtonDown += delegate(object sender, MouseButtonEventArgs e) {
                e.Handled = true;
                try { Process.Start(new ProcessStartInfo(file.FullName) { UseShellExecute = true }); } catch { }
            };

            RequestClipThumbnail(file, thumbImg, fallbackIcon, renderGen);
            Grid.SetColumn(thumbBox, 0);
            grid.Children.Add(thumbBox);

            var textStack = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            textStack.Children.Add(new TextBlock {
                Text = file.Name,
                FontWeight = FontWeights.Medium,
                FontSize = 12.5,
                Foreground = _theme.TextPrimary,
                TextTrimming = TextTrimming.CharacterEllipsis
            });

            double mb = file.Length / (1024.0 * 1024.0);
            string timeStr = file.LastWriteTime.ToString("dd.MM.yyyy  HH:mm:ss");
            textStack.Children.Add(new TextBlock {
                Text = string.Format("{0:0.1} MB  •  {1}", mb, timeStr),
                FontSize = 11,
                Foreground = _theme.TextMuted,
                Margin = new Thickness(0, 3, 0, 0)
            });

            Grid.SetColumn(textStack, 1);
            grid.Children.Add(textStack);

            var actionStack = new StackPanel {
                Orientation = Orientation.Horizontal,
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(8, 0, 0, 0)
            };

            var revealBtn = CreateClipIconActionButton(Icons.Folder, CleanText(_L.ClipsRevealBtn), false);
            revealBtn.Click += delegate {
                try { Process.Start("explorer.exe", string.Format("/select,\"{0}\"", file.FullName)); } catch { }
            };
            actionStack.Children.Add(revealBtn);

            var trimBtn = CreateClipIconActionButton(Icons.Scissors, CleanText(_L.ClipsTrimBtn), false);
            trimBtn.Click += delegate {
                ShowTrimDialog(file.FullName);
            };
            actionStack.Children.Add(trimBtn);

            var delBtn = CreateClipIconActionButton(Icons.Trash, CleanText(_L.ClipsDelete), true);
            delBtn.Click += delegate {
                if (MessageBox.Show(string.Format(CleanText(_L.ClipsDeleteConfirm), file.Name), CleanText(_L.ClipsDeleteTitle), MessageBoxButton.YesNo, MessageBoxImage.Question) == MessageBoxResult.Yes) {
                    try {
                        string cacheToDelete = GetClipThumbCachePath(file);
                        file.Delete();
                        try { if (File.Exists(cacheToDelete)) File.Delete(cacheToDelete); } catch { }
                        if (string.Equals(_selectedClipPath, file.FullName, StringComparison.OrdinalIgnoreCase)) {
                            _selectedClipPath = null;
                        }
                        RefreshClipsList();
                    } catch { }
                }
            };
            actionStack.Children.Add(delBtn);

            Grid.SetColumn(actionStack, 2);
            grid.Children.Add(actionStack);

            card.Child = grid;

            card.MouseLeftButtonDown += delegate(object sender, MouseButtonEventArgs e) {
                card.Focus();
                _selectedClipPath = file.FullName;
                ApplyClipRowSelectionStyles();
                RefreshInspector();
                if (e.ClickCount == 2) {
                    try { Process.Start(new ProcessStartInfo(file.FullName) { UseShellExecute = true }); } catch { }
                }
            };
            card.KeyDown += delegate(object sender, KeyEventArgs e) {
                if (e.Key == Key.Delete) {
                    delBtn.RaiseEvent(new RoutedEventArgs(Button.ClickEvent));
                    e.Handled = true;
                }
            };

            return card;
        }

        private static string GetThumbCacheDir() {
            if (!string.IsNullOrEmpty(_thumbCacheDir)) return _thumbCacheDir;
            try {
                string dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Rewind", "Thumbnails");
                if (!Directory.Exists(dir)) Directory.CreateDirectory(dir);
                _thumbCacheDir = dir;
            } catch {
                _thumbCacheDir = Path.Combine(Path.GetTempPath(), "Rewind_Thumbnails");
                try { if (!Directory.Exists(_thumbCacheDir)) Directory.CreateDirectory(_thumbCacheDir); } catch { }
            }
            return _thumbCacheDir;
        }

        private static string GetClipThumbCachePath(FileInfo file) {
            string raw = (file.FullName ?? "").ToLowerInvariant() + "|" + file.Length.ToString() + "|" + file.LastWriteTimeUtc.Ticks.ToString();
            ulong hash = 14695981039346656037UL;
            for (int i = 0; i < raw.Length; i++) {
                hash ^= (byte)(raw[i] & 0xFF);
                hash *= 1099511628211UL;
                hash ^= (byte)((raw[i] >> 8) & 0xFF);
                hash *= 1099511628211UL;
            }
            return Path.Combine(GetThumbCacheDir(), hash.ToString("x16") + ".jpg");
        }

        private static BitmapImage LoadCachedBitmapImage(string imagePath, int decodeWidth) {
            try {
                if (string.IsNullOrEmpty(imagePath) || !File.Exists(imagePath)) return null;
                var info = new FileInfo(imagePath);
                if (info.Length <= 0) return null;

                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                bmp.CreateOptions = BitmapCreateOptions.IgnoreImageCache;
                bmp.DecodePixelWidth = decodeWidth;
                bmp.UriSource = new Uri(imagePath, UriKind.Absolute);
                bmp.EndInit();
                bmp.Freeze();
                return bmp;
            } catch {
                return null;
            }
        }

        private void RequestClipThumbnail(FileInfo file, System.Windows.Controls.Image targetImg, UIElement fallbackIcon, int renderGen) {
            if (file == null || targetImg == null) return;
            string cachePath = GetClipThumbCachePath(file);

            var cached = LoadCachedBitmapImage(cachePath, 240);
            if (cached != null) {
                targetImg.Source = cached;
                targetImg.Visibility = Visibility.Visible;
                if (fallbackIcon != null) fallbackIcon.Visibility = Visibility.Collapsed;
                return;
            }

            bool startWorker = false;
            lock (_thumbQueueLock) {
                _thumbQueue.Enqueue(new ThumbRequest {
                    ClipPath = file.FullName,
                    CachePath = cachePath,
                    TargetImage = targetImg,
                    FallbackIcon = fallbackIcon,
                    Generation = renderGen
                });
                if (_activeThumbWorkers < 2) {
                    _activeThumbWorkers++;
                    startWorker = true;
                }
            }
            if (startWorker) {
                ThreadPool.QueueUserWorkItem(ProcessThumbnailQueue);
            }
        }

        private void ProcessThumbnailQueue(object state) {
            try {
                while (true) {
                    ThumbRequest req = null;
                    lock (_thumbQueueLock) {
                        while (_thumbQueue.Count > 0) {
                            var candidate = _thumbQueue.Dequeue();
                            if (candidate.Generation == _clipsRenderGeneration) {
                                req = candidate;
                                break;
                            }
                        }
                        if (req == null) {
                            _activeThumbWorkers--;
                            return;
                        }
                    }

                    if (!File.Exists(req.ClipPath)) continue;

                    if (!File.Exists(req.CachePath)) {
                        ExtractClipThumbnail(req.ClipPath, req.CachePath);
                    }

                    var bmp = LoadCachedBitmapImage(req.CachePath, 240);
                    if (bmp != null && req.Generation == _clipsRenderGeneration) {
                        var capturedReq = req;
                        var capturedBmp = bmp;
                        Dispatcher.BeginInvoke((Action)delegate {
                            if (capturedReq.Generation != _clipsRenderGeneration) return;
                            try {
                                capturedReq.TargetImage.Source = capturedBmp;
                                capturedReq.TargetImage.Visibility = Visibility.Visible;
                                if (capturedReq.FallbackIcon != null) capturedReq.FallbackIcon.Visibility = Visibility.Collapsed;
                            } catch { }
                        });
                    }
                }
            } catch {
                lock (_thumbQueueLock) {
                    if (_activeThumbWorkers > 0) _activeThumbWorkers--;
                }
            }
        }

        private void ExtractClipThumbnail(string clipPath, string cachePath) {
            try {
                string ffmpegPath = _engine != null ? _engine.FindOrExtractFfmpeg() : null;
                if (string.IsNullOrEmpty(ffmpegPath) || !File.Exists(ffmpegPath)) return;

                string tmpOut = cachePath + "." + Guid.NewGuid().ToString("N") + ".tmp.jpg";
                string[] seekOffsets = new string[] { "00:00:01", "00:00:00" };
                for (int i = 0; i < seekOffsets.Length; i++) {
                    try {
                        var psi = new ProcessStartInfo {
                            FileName = ffmpegPath,
                            Arguments = string.Format("-y -ss {0} -i \"{1}\" -frames:v 1 -vf \"scale=320:-2\" -q:v 4 \"{2}\"", seekOffsets[i], clipPath, tmpOut),
                            UseShellExecute = false,
                            CreateNoWindow = true,
                            RedirectStandardOutput = true,
                            RedirectStandardError = true
                        };
                        using (var p = Process.Start(psi)) {
                            if (p != null) {
                                p.StandardOutput.ReadToEnd();
                                p.StandardError.ReadToEnd();
                                if (!p.WaitForExit(6000)) {
                                    try { p.Kill(); } catch { }
                                }
                            }
                        }
                        if (File.Exists(tmpOut) && new FileInfo(tmpOut).Length > 0) {
                            if (File.Exists(cachePath)) {
                                try { File.Delete(tmpOut); } catch { }
                            } else {
                                File.Move(tmpOut, cachePath);
                            }
                            return;
                        }
                    } catch { }
                    try { if (File.Exists(tmpOut)) File.Delete(tmpOut); } catch { }
                }
            } catch { }
        }

        private Button CreateClipIconActionButton(string iconPath, string tooltip, bool isDanger) {
            var btn = new Button {
                Cursor = System.Windows.Input.Cursors.Hand,
                Width = 28,
                Height = 26,
                Background = Brushes.Transparent,
                BorderBrush = Brushes.Transparent,
                BorderThickness = new Thickness(1),
                Margin = new Thickness(2, 0, 0, 0),
                ToolTip = tooltip
            };
            StyleModernButton(btn, 5);

            Brush defaultBrush = isDanger ? _theme.TextMuted : _theme.TextSecondary;
            var icon = Icons.Create(iconPath, defaultBrush, 13, 1.75);
            btn.Content = icon;

            btn.MouseEnter += delegate {
                if (isDanger) {
                    btn.Background = _theme.DangerSoftBg;
                    btn.BorderBrush = Brushes.Transparent;
                    Icons.SetBrush(icon, _theme.DangerFg);
                } else {
                    btn.Background = _theme.ButtonHoverBg;
                    btn.BorderBrush = _theme.ButtonBorder;
                    Icons.SetBrush(icon, _theme.TextPrimary);
                }
            };
            btn.MouseLeave += delegate {
                btn.Background = Brushes.Transparent;
                btn.BorderBrush = Brushes.Transparent;
                Icons.SetBrush(icon, defaultBrush);
            };

            return btn;
        }

        // ---------------------------------------------------------------------
        // ASYNC TRIM DIALOG
        // ---------------------------------------------------------------------
        private void ShowTrimDialog(string filePath) {
            try {
                var dlg = new Window {
                    Title = CleanText(_L.TrimDialogTitle),
                    Width = 420,
                    Height = 235,
                    WindowStartupLocation = WindowStartupLocation.CenterOwner,
                    Owner = this,
                    ResizeMode = ResizeMode.NoResize,
                    WindowStyle = WindowStyle.None,
                    AllowsTransparency = true,
                    Background = Brushes.Transparent,
                    ShowInTaskbar = false,
                    FontFamily = new FontFamily("Segoe UI Variable Text, Segoe UI, sans-serif")
                };

                var border = new Border {
                    Background = _theme.CardBg,
                    BorderBrush = _theme.CardBorder,
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(10),
                    Padding = new Thickness(20)
                };

                var root = new StackPanel { Orientation = Orientation.Vertical };

                var headerGrid = new Grid { Margin = new Thickness(0, 0, 0, 16) };
                headerGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                headerGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

                var titleStack = new StackPanel();
                var titleRow = new StackPanel { Orientation = Orientation.Horizontal };
                titleRow.Children.Add(Icons.Create(Icons.Scissors, _theme.AccentRec, 15, 1.8));
                titleRow.Children.Add(new TextBlock {
                    Text = CleanText(_L.TrimDialogTitle),
                    FontSize = 14,
                    FontWeight = FontWeights.SemiBold,
                    Foreground = _theme.TextPrimary,
                    Margin = new Thickness(8, 0, 0, 0),
                    VerticalAlignment = VerticalAlignment.Center
                });
                titleStack.Children.Add(titleRow);
                titleStack.Children.Add(new TextBlock {
                    Text = Path.GetFileName(filePath),
                    FontSize = 11,
                    Foreground = _theme.TextSecondary,
                    Margin = new Thickness(23, 3, 0, 0),
                    TextTrimming = TextTrimming.CharacterEllipsis
                });
                Grid.SetColumn(titleStack, 0);
                headerGrid.Children.Add(titleStack);

                var closeBtn = new Button {
                    Cursor = System.Windows.Input.Cursors.Hand,
                    Width = 26,
                    Height = 26,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Content = Icons.Create(Icons.Close, _theme.TextSecondary, 11, 1.8)
                };
                StyleModernButton(closeBtn, 5);
                closeBtn.MouseEnter += delegate { closeBtn.Background = _theme.ButtonHoverBg; };
                closeBtn.MouseLeave += delegate { closeBtn.Background = Brushes.Transparent; };
                closeBtn.Click += delegate { dlg.Close(); };
                Grid.SetColumn(closeBtn, 1);
                headerGrid.Children.Add(closeBtn);
                root.Children.Add(headerGrid);

                var inputsGrid = new Grid { Margin = new Thickness(0, 0, 0, 18) };
                inputsGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                inputsGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(14) });
                inputsGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

                var startStack = new StackPanel();
                startStack.Children.Add(new TextBlock {
                    Text = CleanText(_L.TrimStartLabel),
                    FontSize = 11.5,
                    Foreground = _theme.TextSecondary,
                    Margin = new Thickness(0, 0, 0, 5)
                });
                var startBox = new TextBox {
                    Text = "0",
                    FontSize = 12.5,
                    Padding = new Thickness(9, 6, 9, 6),
                    Background = _theme.InputBg,
                    Foreground = _theme.TextPrimary,
                    BorderBrush = _theme.InputBorder,
                    BorderThickness = new Thickness(1),
                    CaretBrush = _theme.TextPrimary
                };
                startStack.Children.Add(startBox);
                Grid.SetColumn(startStack, 0);
                inputsGrid.Children.Add(startStack);

                var endStack = new StackPanel();
                endStack.Children.Add(new TextBlock {
                    Text = CleanText(_L.TrimEndLabel),
                    FontSize = 11.5,
                    Foreground = _theme.TextSecondary,
                    Margin = new Thickness(0, 0, 0, 5)
                });
                var endBox = new TextBox {
                    Text = "15",
                    FontSize = 12.5,
                    Padding = new Thickness(9, 6, 9, 6),
                    Background = _theme.InputBg,
                    Foreground = _theme.TextPrimary,
                    BorderBrush = _theme.InputBorder,
                    BorderThickness = new Thickness(1),
                    CaretBrush = _theme.TextPrimary
                };
                endStack.Children.Add(endBox);
                Grid.SetColumn(endStack, 2);
                inputsGrid.Children.Add(endStack);

                root.Children.Add(inputsGrid);

                var btnGrid = new Grid();
                btnGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                btnGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

                var cancelBtn = CreateSecondaryActionButton(CleanText(_L.TrimCancelBtn), null);
                cancelBtn.Margin = new Thickness(0, 0, 8, 0);
                cancelBtn.Click += delegate { dlg.Close(); };

                var saveBtn = new Button {
                    Cursor = System.Windows.Input.Cursors.Hand,
                    Height = 30,
                    Background = _theme.AccentRec,
                    BorderThickness = new Thickness(0),
                    Foreground = _theme.AccentRecFg,
                    FontSize = 12,
                    FontWeight = FontWeights.SemiBold,
                    Padding = new Thickness(14, 0, 14, 0),
                    Content = CleanText(_L.TrimSaveBtn)
                };
                StyleModernButton(saveBtn, 6);
                saveBtn.MouseEnter += delegate { if (saveBtn.IsEnabled) saveBtn.Background = _theme.AccentRecHover; };
                saveBtn.MouseLeave += delegate { if (saveBtn.IsEnabled) saveBtn.Background = _theme.AccentRec; };

                saveBtn.Click += delegate {
                    double startSec = 0;
                    double endSec = 0;
                    if (!double.TryParse((startBox.Text ?? "").Replace(',', '.'), System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out startSec) || startSec < 0) {
                        MessageBox.Show(CleanText(_L.TrimInvalidStart), "Rewind", MessageBoxButton.OK, MessageBoxImage.Warning);
                        return;
                    }
                    if (!double.TryParse((endBox.Text ?? "").Replace(',', '.'), System.Globalization.NumberStyles.Any, System.Globalization.CultureInfo.InvariantCulture, out endSec) || endSec <= startSec) {
                        MessageBox.Show(CleanText(_L.TrimInvalidEnd), "Rewind", MessageBoxButton.OK, MessageBoxImage.Warning);
                        return;
                    }

                    saveBtn.IsEnabled = false;
                    cancelBtn.IsEnabled = false;
                    closeBtn.IsEnabled = false;
                    startBox.IsEnabled = false;
                    endBox.IsEnabled = false;
                    saveBtn.Opacity = 0.7;
                    saveBtn.Content = CleanText(_L.TrimProcessing);

                    ThreadPool.QueueUserWorkItem(delegate {
                        string outPath = null;
                        bool ok = _engine.TrimClip(filePath, startSec, endSec, out outPath);

                        Dispatcher.BeginInvoke(new Action(delegate {
                            if (ok) {
                                try { dlg.Close(); } catch { }
                                _selectedClipPath = outPath;
                                RefreshClipsList();
                                _lastSavedClipPath = outPath;
                                if (_toastBanner != null && _toastText != null && _toastOpenBtn != null) {
                                    _toastBanner.Background = _theme.StatusBadgeBg;
                                    _toastBanner.BorderBrush = _theme.StatusBadgeBorder;
                                    _toastIconHost.Child = Icons.Create(Icons.Scissors, _theme.StatusLiveDot, 13, 1.9);
                                    _toastText.Foreground = _theme.StatusBadgeFg;
                                    _toastText.Text = CleanText(_L.TrimSuccess) + " " + Path.GetFileName(outPath);
                                    _toastOpenBtn.Visibility = Visibility.Visible;
                                    _toastBanner.Visibility = Visibility.Visible;
                                }
                            } else {
                                saveBtn.IsEnabled = true;
                                cancelBtn.IsEnabled = true;
                                closeBtn.IsEnabled = true;
                                startBox.IsEnabled = true;
                                endBox.IsEnabled = true;
                                saveBtn.Opacity = 1.0;
                                saveBtn.Content = CleanText(_L.TrimSaveBtn);
                                MessageBox.Show(CleanText(_L.TrimError), "Rewind", MessageBoxButton.OK, MessageBoxImage.Error);
                            }
                        }));
                    });
                };

                var btnsStack = new StackPanel { Orientation = Orientation.Horizontal };
                btnsStack.Children.Add(cancelBtn);
                btnsStack.Children.Add(saveBtn);
                Grid.SetColumn(btnsStack, 1);
                btnGrid.Children.Add(btnsStack);

                root.Children.Add(btnGrid);
                border.Child = root;
                dlg.Content = border;
                dlg.ShowDialog();
            } catch {
            }
        }

        private void OpenClipsFolder() {
            try {
                string clipsDir = _settings.ClipsFolder;
                if (!Directory.Exists(clipsDir)) {
                    Directory.CreateDirectory(clipsDir);
                }
                Process.Start("explorer.exe", clipsDir);
            } catch { }
        }
    }
}
