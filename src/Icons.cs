using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Shapes;

namespace ClipFlow {
    /// <summary>
    /// Crisp monochrome vector icons (24x24 grid) for Rewind Windows UI.
    /// Avoids emojis and bitmap scaling artifacts across DPIs.
    /// </summary>
    public static class Icons {
        // Brand & Capture
        public const string BrandRewind = "M 3 12 A 9 9 0 1 0 5.6 5.6 L 3 8 M 3 3 L 3 8 L 8 8 M 10 9 L 16 12 L 10 15 Z";
        public const string RecordRing = "M 12 3 A 9 9 0 1 0 12 21 A 9 9 0 1 0 12 3 Z";
        public const string RecordDot = "M 12 8 A 4 4 0 1 0 12 16 A 4 4 0 1 0 12 8 Z";

        // Navigation
        public const string Clips = "M 4 5 L 20 5 A 2 2 0 0 1 22 7 L 22 17 A 2 2 0 0 1 20 19 L 4 19 A 2 2 0 0 1 2 17 L 2 7 A 2 2 0 0 1 4 5 Z M 7 5 L 7 19 M 17 5 L 17 19 M 2 9.5 L 7 9.5 M 2 14.5 L 7 14.5 M 17 9.5 L 22 9.5 M 17 14.5 L 22 14.5";
        public const string Video = "M 3 6 L 14 6 A 2 2 0 0 1 16 8 L 16 16 A 2 2 0 0 1 14 18 L 3 18 A 2 2 0 0 1 1 16 L 1 8 A 2 2 0 0 1 3 6 Z M 16 10.5 L 22.5 7 L 22.5 17 L 16 13.5 Z";
        public const string Audio = "M 11 5 L 6 9 L 2 9 L 2 15 L 6 15 L 11 19 Z M 15.5 8.5 A 5 5 0 0 1 15.5 15.5 M 19 5 A 10 10 0 0 1 19 19";
        public const string Hotkeys = "M 3 6 L 21 6 A 2 2 0 0 1 23 8 L 23 16 A 2 2 0 0 1 21 18 L 3 18 A 2 2 0 0 1 1 16 L 1 8 A 2 2 0 0 1 3 6 Z M 6 10 L 7 10 M 10 10 L 11 10 M 14 10 L 15 10 M 18 10 L 19 10 M 7 14 L 17 14";
        public const string Sliders = "M 4 21 L 4 14 M 4 10 L 4 3 M 12 21 L 12 12 M 12 8 L 12 3 M 20 21 L 20 16 M 20 12 L 20 3 M 1 14 L 7 14 M 9 8 L 15 8 M 17 16 L 23 16";
        public const string Info = "M 12 2 A 10 10 0 1 0 12 22 A 10 10 0 1 0 12 2 Z M 12 16 L 12 12 M 12 8.2 L 12 8";

        // Actions & Controls
        public const string Play = "M 7 5 L 19 12 L 7 19 Z";
        public const string Pause = "M 7 5 L 10.5 5 L 10.5 19 L 7 19 Z M 13.5 5 L 17 5 L 17 19 L 13.5 19 Z";
        public const string Folder = "M 3 6 A 2 2 0 0 1 5 4 L 9 4 L 11 6 L 19 6 A 2 2 0 0 1 21 8 L 21 17 A 2 2 0 0 1 19 19 L 5 19 A 2 2 0 0 1 3 17 Z";
        public const string Scissors = "M 6 9 A 3 3 0 1 0 6 3 A 3 3 0 1 0 6 9 Z M 6 21 A 3 3 0 1 0 6 15 A 3 3 0 1 0 6 21 Z M 20 4 L 8.1 15.9 M 14.5 14.5 L 20 20 M 8.1 8.1 L 12 12";
        public const string Trash = "M 3 6 L 21 6 M 8 6 L 8 4 A 2 2 0 0 1 10 2 L 14 2 A 2 2 0 0 1 16 4 L 16 6 M 19 6 L 18 20 A 2 2 0 0 1 16 22 L 8 22 A 2 2 0 0 1 6 20 L 5 6 M 10 11 L 10 17 M 14 11 L 14 17";
        public const string Search = "M 11 3 A 8 8 0 1 0 11 19 A 8 8 0 1 0 11 3 Z M 21 21 L 16.65 16.65";
        public const string ChevronDown = "M 6 9 L 12 15 L 18 9";
        public const string ChevronRight = "M 9 6 L 15 12 L 9 18";
        public const string Check = "M 5 13 L 9 17 L 19 7";
        public const string Close = "M 6 6 L 18 18 M 18 6 L 6 18";
        public const string Minimize = "M 5 12 L 19 12";
        public const string Sun = "M 12 7 A 5 5 0 1 0 12 17 A 5 5 0 1 0 12 7 Z M 12 2 L 12 4 M 12 20 L 12 22 M 4.9 4.9 L 6.3 6.3 M 17.7 17.7 L 19.1 19.1 M 2 12 L 4 12 M 20 12 L 22 12 M 6.3 17.7 L 4.9 19.1 M 19.1 4.9 L 17.7 6.3";
        public const string Moon = "M 21 12.8 A 9 9 0 1 1 11.2 3 A 7 7 0 0 0 21 12.8 Z";
        public const string Cpu = "M 6 6 L 18 6 L 18 18 L 6 18 Z M 9 2 L 9 6 M 15 2 L 15 6 M 9 18 L 9 22 M 15 18 L 15 22 M 2 9 L 6 9 M 2 15 L 6 15 M 18 9 L 22 9 M 18 15 L 22 15 M 10 10 L 14 10 L 14 14 L 10 14 Z";
        public const string Globe = "M 12 2 A 10 10 0 1 0 12 22 A 10 10 0 1 0 12 2 Z M 2 12 L 22 12 M 12 2 A 15 15 0 0 1 16 12 A 15 15 0 0 1 12 22 A 15 15 0 0 1 8 12 A 15 15 0 0 1 12 2 Z";
        public const string ArrowUpRight = "M 7 17 L 17 7 M 8 7 L 17 7 L 17 16";

        public static FrameworkElement Create(string pathData, Brush brush, double size = 15, double strokeThickness = 1.75, bool filled = false) {
            var canvas = new Canvas {
                Width = 24,
                Height = 24,
                SnapsToDevicePixels = true
            };

            var path = new Path {
                Data = Geometry.Parse(pathData),
                SnapsToDevicePixels = true
            };

            if (filled) {
                path.Fill = brush;
            } else {
                path.Stroke = brush;
                path.StrokeThickness = strokeThickness;
                path.StrokeStartLineCap = PenLineCap.Round;
                path.StrokeEndLineCap = PenLineCap.Round;
                path.StrokeLineJoin = PenLineJoin.Round;
            }

            canvas.Children.Add(path);

            return new Viewbox {
                Width = size,
                Height = size,
                Stretch = Stretch.Uniform,
                Child = canvas,
                VerticalAlignment = VerticalAlignment.Center,
                HorizontalAlignment = HorizontalAlignment.Center
            };
        }

        public static FrameworkElement CreateRecordGlyph(Brush ringBrush, Brush dotBrush, double size = 14) {
            var canvas = new Canvas {
                Width = 24,
                Height = 24,
                SnapsToDevicePixels = true
            };

            var ring = new Path {
                Data = Geometry.Parse(RecordRing),
                Stroke = ringBrush,
                StrokeThickness = 2.0,
                SnapsToDevicePixels = true
            };

            var dot = new Path {
                Data = Geometry.Parse(RecordDot),
                Fill = dotBrush,
                SnapsToDevicePixels = true
            };

            canvas.Children.Add(ring);
            canvas.Children.Add(dot);

            return new Viewbox {
                Width = size,
                Height = size,
                Stretch = Stretch.Uniform,
                Child = canvas,
                VerticalAlignment = VerticalAlignment.Center,
                HorizontalAlignment = HorizontalAlignment.Center
            };
        }

        public static void SetBrush(UIElement iconElement, Brush brush, bool filled = false) {
            var vb = iconElement as Viewbox;
            if (vb == null) return;
            var canvas = vb.Child as Canvas;
            if (canvas == null) return;
            foreach (UIElement child in canvas.Children) {
                var p = child as Path;
                if (p != null) {
                    if (filled) {
                        p.Fill = brush;
                    } else {
                        p.Stroke = brush;
                    }
                }
            }
        }
    }
}
