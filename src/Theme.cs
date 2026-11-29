using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Forms;
using System.Windows.Input;
using System.Windows.Media;
using Brush = System.Windows.Media.Brush;
using Brushes = System.Windows.Media.Brushes;
using Color = System.Windows.Media.Color;

namespace ClipFlow {
    // -------------------------------------------------------------------------
    // REWIND TRAY CONTEXT MENU RENDERER (CHARCOAL-BLACK + DEEP DARK NAVY)
    // -------------------------------------------------------------------------
    public class RewindTrayColorTable : ProfessionalColorTable {
        public override System.Drawing.Color MenuBorder { get { return System.Drawing.Color.FromArgb(38, 41, 52); } }
        public override System.Drawing.Color ToolStripDropDownBackground { get { return System.Drawing.Color.FromArgb(17, 19, 24); } }
        public override System.Drawing.Color ImageMarginGradientBegin { get { return System.Drawing.Color.FromArgb(17, 19, 24); } }
        public override System.Drawing.Color ImageMarginGradientMiddle { get { return System.Drawing.Color.FromArgb(17, 19, 24); } }
        public override System.Drawing.Color ImageMarginGradientEnd { get { return System.Drawing.Color.FromArgb(17, 19, 24); } }
        public override System.Drawing.Color MenuItemSelected { get { return System.Drawing.Color.FromArgb(21, 53, 110); } }
        public override System.Drawing.Color MenuItemBorder { get { return System.Drawing.Color.Transparent; } }
        public override System.Drawing.Color SeparatorDark { get { return System.Drawing.Color.FromArgb(34, 37, 46); } }
        public override System.Drawing.Color SeparatorLight { get { return System.Drawing.Color.Transparent; } }
    }

    public class RewindTrayRenderer : ToolStripProfessionalRenderer {
        public RewindTrayRenderer() : base(new RewindTrayColorTable()) { }

        protected override void OnRenderMenuItemBackground(ToolStripItemRenderEventArgs e) {
            if (!e.Item.Enabled) return;
            Rectangle rc = new Rectangle(4, 1, e.Item.Width - 8, e.Item.Height - 2);
            if (e.Item.Selected) {
                e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
                using (var brush = new SolidBrush(System.Drawing.Color.FromArgb(22, 54, 112)))
                using (var pen = new System.Drawing.Pen(System.Drawing.Color.FromArgb(44, 92, 180), 1))
                using (var path = GetRoundedRect(rc, 5)) {
                    e.Graphics.FillPath(brush, path);
                    e.Graphics.DrawPath(pen, path);
                }
            }
        }

        protected override void OnRenderItemText(ToolStripItemTextRenderEventArgs e) {
            e.Graphics.TextRenderingHint = TextRenderingHint.ClearTypeGridFit;
            string tag = e.Item.Tag != null ? e.Item.Tag.ToString() : "";

            if (!e.Item.Enabled) {
                if (tag == "header") {
                    e.TextColor = System.Drawing.Color.FromArgb(242, 244, 248);
                } else if (tag == "status_live") {
                    e.TextColor = System.Drawing.Color.FromArgb(176, 202, 248);
                } else if (tag == "status_paused") {
                    e.TextColor = System.Drawing.Color.FromArgb(235, 194, 120);
                } else {
                    e.TextColor = System.Drawing.Color.FromArgb(136, 142, 158);
                }
            } else {
                if (tag == "exit") {
                    e.TextColor = e.Item.Selected
                        ? System.Drawing.Color.FromArgb(245, 175, 182)
                        : System.Drawing.Color.FromArgb(224, 144, 152);
                } else {
                    e.TextColor = e.Item.Selected
                        ? System.Drawing.Color.White
                        : System.Drawing.Color.FromArgb(224, 228, 236);
                }
            }

            if (tag == "status_live" || tag == "status_paused") {
                e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
                System.Drawing.Color dotColor = (tag == "status_live")
                    ? System.Drawing.Color.FromArgb(52, 107, 209)
                    : System.Drawing.Color.FromArgb(235, 184, 96);
                int dotSize = 6;
                int dotX = e.TextRectangle.X - 2;
                int dotY = (e.Item.Height - dotSize) / 2;
                using (var dotBrush = new SolidBrush(dotColor)) {
                    e.Graphics.FillEllipse(dotBrush, dotX, dotY, dotSize, dotSize);
                }
                Rectangle shifted = new Rectangle(
                    e.TextRectangle.X + 10,
                    e.TextRectangle.Y,
                    Math.Max(10, e.TextRectangle.Width - 10),
                    e.TextRectangle.Height
                );
                e.TextRectangle = shifted;
            }

            base.OnRenderItemText(e);

            var menuItem = e.Item as ToolStripMenuItem;
            if (menuItem != null && !string.IsNullOrEmpty(menuItem.ShortcutKeyDisplayString)) {
                string sc = menuItem.ShortcutKeyDisplayString;
                using (Font scFont = new Font(e.TextFont.FontFamily, 8.25f, System.Drawing.FontStyle.Regular)) {
                    System.Drawing.Size scSize = TextRenderer.MeasureText(sc, scFont);
                    int x = e.Item.Width - scSize.Width - 12;
                    int y = (e.Item.Height - scSize.Height) / 2;
                    System.Drawing.Color scColor = e.Item.Selected
                        ? System.Drawing.Color.FromArgb(204, 218, 245)
                        : System.Drawing.Color.FromArgb(124, 132, 150);
                    TextRenderer.DrawText(e.Graphics, sc, scFont, new System.Drawing.Point(x, y), scColor);
                }
            }
        }

        protected override void OnRenderSeparator(ToolStripSeparatorRenderEventArgs e) {
            int y = e.Item.Height / 2;
            using (var pen = new System.Drawing.Pen(System.Drawing.Color.FromArgb(34, 37, 46), 1)) {
                e.Graphics.DrawLine(pen, 8, y, e.Item.Width - 8, y);
            }
        }

        protected override void OnRenderToolStripBorder(ToolStripRenderEventArgs e) {
            Rectangle rc = new Rectangle(0, 0, e.ToolStrip.Width - 1, e.ToolStrip.Height - 1);
            using (var pen = new System.Drawing.Pen(System.Drawing.Color.FromArgb(42, 46, 58))) {
                e.Graphics.DrawRectangle(pen, rc);
            }
        }

        private static GraphicsPath GetRoundedRect(Rectangle bounds, int radius) {
            int diameter = radius * 2;
            GraphicsPath path = new GraphicsPath();
            path.AddArc(bounds.X, bounds.Y, diameter, diameter, 180, 90);
            path.AddArc(bounds.Right - diameter, bounds.Y, diameter, diameter, 270, 90);
            path.AddArc(bounds.Right - diameter, bounds.Bottom - diameter, diameter, diameter, 0, 90);
            path.AddArc(bounds.X, bounds.Bottom - diameter, diameter, diameter, 90, 90);
            path.CloseFigure();
            return path;
        }
    }

    // -------------------------------------------------------------------------
    // REWIND DESIGN TOKENS (CHARCOAL-BLACK + DEEP DARK NAVY ACCENTS)
    // -------------------------------------------------------------------------
    public class ThemePalette {
        public static bool IsDarkActive = true;

        public bool IsDark { get; set; }
        public Brush WindowBg { get; set; }
        public Brush WindowBorder { get; set; }
        public Brush SidebarBg { get; set; }
        public Brush SidebarBorder { get; set; }
        public Brush ContentBg { get; set; }
        public Brush FooterBg { get; set; }
        public Brush CardBg { get; set; }
        public Brush CardBorder { get; set; }
        public Brush RowDivider { get; set; }
        public Brush RowHoverBg { get; set; }
        public Brush TextPrimary { get; set; }
        public Brush TextSecondary { get; set; }
        public Brush TextMuted { get; set; }
        public Brush InputBg { get; set; }
        public Brush InputBorder { get; set; }
        public Brush InputFocusBorder { get; set; }
        public Brush ButtonBg { get; set; }
        public Brush ButtonBorder { get; set; }
        public Brush ButtonHoverBg { get; set; }
        public Brush PillUnselectedBg { get; set; }
        public Brush PillUnselectedBorder { get; set; }
        public Brush PillUnselectedFg { get; set; }
        public Brush PillSelectedBg { get; set; }
        public Brush PillSelectedBorder { get; set; }
        public Brush PillSelectedFg { get; set; }
        public Brush AccentRec { get; set; }
        public Brush AccentRecHover { get; set; }
        public Brush AccentRecFg { get; set; }
        public Brush AccentRecSoft { get; set; }
        public Brush AccentRecBorder { get; set; }
        public Brush AccentSlate { get; set; }
        public Brush AccentSlateSoft { get; set; }
        public Brush StatusBadgeBg { get; set; }
        public Brush StatusBadgeBorder { get; set; }
        public Brush StatusBadgeFg { get; set; }
        public Brush StatusLiveDot { get; set; }
        public Brush StatusPausedDot { get; set; }
        public Brush StatusPausedFg { get; set; }
        public Brush DangerFg { get; set; }
        public Brush DangerSoftBg { get; set; }

        private static SolidColorBrush Freeze(byte r, byte g, byte b) {
            var br = new SolidColorBrush(Color.FromRgb(r, g, b));
            br.Freeze();
            return br;
        }

        private static SolidColorBrush FreezeAlpha(byte a, byte r, byte g, byte b) {
            var br = new SolidColorBrush(Color.FromArgb(a, r, g, b));
            br.Freeze();
            return br;
        }

        public static ThemePalette Dark() {
            IsDarkActive = true;
            return new ThemePalette {
                IsDark = true,
                WindowBg = Freeze(12, 13, 16),             // #0C0D10 charcoal-black obsidian
                WindowBorder = Freeze(35, 38, 49),         // #232631 neutral dark gray border
                SidebarBg = Freeze(17, 19, 24),            // #111318 charcoal sidebar & top bar
                SidebarBorder = Freeze(33, 36, 46),        // #21242E
                ContentBg = Freeze(12, 13, 16),            // #0C0D10
                FooterBg = Freeze(14, 16, 20),             // #0E1014
                CardBg = Freeze(22, 24, 31),               // #16181F neutral dark charcoal card
                CardBorder = Freeze(37, 40, 52),           // #252834
                RowDivider = Freeze(31, 34, 44),           // #1F222C
                RowHoverBg = Freeze(28, 31, 40),           // #1C1F28
                TextPrimary = Freeze(242, 244, 248),       // #F2F4F8 crisp off-white
                TextSecondary = Freeze(161, 167, 181),     // #A1A7B5 neutral cool gray
                TextMuted = Freeze(106, 112, 128),         // #6A7080
                InputBg = Freeze(14, 16, 21),              // #0E1015
                InputBorder = Freeze(42, 46, 58),          // #2A2E3A
                InputFocusBorder = Freeze(45, 96, 189),    // #2D60BD deep navy focus ring
                ButtonBg = Freeze(28, 31, 40),             // #1C1F28 neutral charcoal button
                ButtonBorder = Freeze(45, 49, 62),         // #2D313E
                ButtonHoverBg = Freeze(35, 39, 52),        // #232734
                PillUnselectedBg = Freeze(18, 20, 26),     // #12141A
                PillUnselectedBorder = Freeze(38, 41, 52), // #262934
                PillUnselectedFg = Freeze(161, 167, 181),
                PillSelectedBg = Freeze(21, 53, 110),      // #15356E deep dark navy pill
                PillSelectedBorder = Freeze(42, 91, 179),  // #2A5BB3
                PillSelectedFg = Freeze(255, 255, 255),
                AccentRec = Freeze(22, 58, 122),           // #163A7A very dark navy primary CTA
                AccentRecHover = Freeze(29, 75, 158),      // #1D4B9E hover navy
                AccentRecFg = Freeze(255, 255, 255),       // Crisp white on deep navy
                AccentRecSoft = FreezeAlpha(72, 22, 58, 122),
                AccentRecBorder = Freeze(45, 96, 189),     // #2D60BD
                AccentSlate = Freeze(66, 118, 212),        // #4276D4 legible navy-blue accent icons
                AccentSlateSoft = FreezeAlpha(52, 22, 58, 122),
                StatusBadgeBg = FreezeAlpha(64, 21, 53, 110),
                StatusBadgeBorder = Freeze(42, 91, 179),
                StatusBadgeFg = Freeze(192, 214, 252),
                StatusLiveDot = Freeze(61, 117, 214),
                StatusPausedDot = Freeze(230, 178, 88),
                StatusPausedFg = Freeze(240, 208, 144),
                DangerFg = Freeze(232, 134, 142),
                DangerSoftBg = FreezeAlpha(30, 232, 134, 142)
            };
        }

        public static ThemePalette Light() {
            IsDarkActive = false;
            return new ThemePalette {
                IsDark = false,
                WindowBg = Freeze(244, 245, 247),          // #F4F5F7 neutral light gray
                WindowBorder = Freeze(212, 216, 224),      // #D4D8E0
                SidebarBg = Freeze(235, 237, 241),         // #EBEDF1
                SidebarBorder = Freeze(212, 216, 224),
                ContentBg = Freeze(244, 245, 247),
                FooterBg = Freeze(237, 239, 243),
                CardBg = Freeze(255, 255, 255),            // #FFFFFF
                CardBorder = Freeze(216, 220, 228),        // #D8DCE4
                RowDivider = Freeze(232, 235, 240),
                RowHoverBg = Freeze(246, 248, 252),
                TextPrimary = Freeze(17, 19, 24),          // #111318 obsidian ink
                TextSecondary = Freeze(74, 80, 94),        // #4A505E
                TextMuted = Freeze(110, 118, 134),         // #6E7686
                InputBg = Freeze(248, 249, 251),
                InputBorder = Freeze(205, 210, 220),
                InputFocusBorder = Freeze(22, 58, 122),    // #163A7A
                ButtonBg = Freeze(255, 255, 255),
                ButtonBorder = Freeze(205, 210, 220),
                ButtonHoverBg = Freeze(238, 240, 245),
                PillUnselectedBg = Freeze(239, 241, 245),
                PillUnselectedBorder = Freeze(214, 218, 226),
                PillUnselectedFg = Freeze(74, 80, 94),
                PillSelectedBg = Freeze(22, 58, 122),      // #163A7A deep dark navy
                PillSelectedBorder = Freeze(22, 58, 122),
                PillSelectedFg = Freeze(255, 255, 255),
                AccentRec = Freeze(22, 58, 122),           // #163A7A very dark navy
                AccentRecHover = Freeze(29, 75, 158),      // #1D4B9E
                AccentRecFg = Freeze(255, 255, 255),
                AccentRecSoft = FreezeAlpha(26, 22, 58, 122),
                AccentRecBorder = FreezeAlpha(110, 22, 58, 122),
                AccentSlate = Freeze(22, 58, 122),
                AccentSlateSoft = FreezeAlpha(20, 22, 58, 122),
                StatusBadgeBg = FreezeAlpha(24, 22, 58, 122),
                StatusBadgeBorder = FreezeAlpha(95, 22, 58, 122),
                StatusBadgeFg = Freeze(18, 48, 102),
                StatusLiveDot = Freeze(28, 72, 152),
                StatusPausedDot = Freeze(206, 146, 56),
                StatusPausedFg = Freeze(142, 92, 22),
                DangerFg = Freeze(192, 68, 78),
                DangerSoftBg = FreezeAlpha(22, 192, 68, 78)
            };
        }
    }

    // -------------------------------------------------------------------------
    // CRISP STUDIO SWITCH CONTROL
    // -------------------------------------------------------------------------
    public class RewindToggle : ContentControl {
        private bool _isChecked;
        private Border _track;
        private Border _knob;

        public event Action<bool> CheckedChanged;

        public bool IsChecked {
            get { return _isChecked; }
            set {
                if (_isChecked != value) {
                    _isChecked = value;
                    UpdateVisual();
                    if (CheckedChanged != null) CheckedChanged(_isChecked);
                }
            }
        }

        public RewindToggle(bool initialChecked = false) {
            _isChecked = initialChecked;
            Cursor = System.Windows.Input.Cursors.Hand;
            Width = 38;
            Height = 20;

            _track = new Border {
                Width = 38,
                Height = 20,
                CornerRadius = new CornerRadius(10),
                BorderThickness = new Thickness(1)
            };

            _knob = new Border {
                Width = 14,
                Height = 14,
                CornerRadius = new CornerRadius(7),
                VerticalAlignment = VerticalAlignment.Center
            };

            var grid = new Grid();
            grid.Children.Add(_track);
            grid.Children.Add(_knob);
            Content = grid;

            UpdateVisual();

            MouseLeftButtonDown += delegate(object s, MouseButtonEventArgs e) {
                IsChecked = !IsChecked;
                e.Handled = true;
            };
        }

        public void UpdateVisual() {
            if (_isChecked) {
                if (ThemePalette.IsDarkActive) {
                    _track.Background = new SolidColorBrush(Color.FromRgb(22, 58, 122));
                    _track.BorderBrush = new SolidColorBrush(Color.FromRgb(45, 96, 189));
                    _knob.Background = Brushes.White;
                } else {
                    _track.Background = new SolidColorBrush(Color.FromRgb(22, 58, 122));
                    _track.BorderBrush = new SolidColorBrush(Color.FromRgb(16, 44, 94));
                    _knob.Background = Brushes.White;
                }
                _knob.HorizontalAlignment = System.Windows.HorizontalAlignment.Right;
                _knob.Margin = new Thickness(0, 0, 3, 0);
            } else {
                if (ThemePalette.IsDarkActive) {
                    _track.Background = new SolidColorBrush(Color.FromRgb(34, 37, 47));
                    _track.BorderBrush = new SolidColorBrush(Color.FromRgb(52, 57, 72));
                    _knob.Background = new SolidColorBrush(Color.FromRgb(161, 167, 181));
                } else {
                    _track.Background = new SolidColorBrush(Color.FromRgb(210, 214, 224));
                    _track.BorderBrush = new SolidColorBrush(Color.FromRgb(186, 192, 206));
                    _knob.Background = Brushes.White;
                }
                _knob.HorizontalAlignment = System.Windows.HorizontalAlignment.Left;
                _knob.Margin = new Thickness(3, 0, 0, 0);
            }
        }
    }
}
