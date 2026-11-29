using System;
using System.Collections.Generic;

namespace ClipFlow {
    public class UiStrings {
        // Navigation
        public string NavClips { get; set; }
        public string NavVideo { get; set; }
        public string NavAudio { get; set; }
        public string NavHotkeys { get; set; }
        public string NavSystem { get; set; }
        public string NavAbout { get; set; }

        // Hero Card
        public string HeroHotkeyPrefix { get; set; }
        public string HeroTitleFormat { get; set; }
        public string HeroSubtitle { get; set; }
        public string HeroButton { get; set; }

        // Sidebar Footer
        public string SidebarStatusActive { get; set; }
        public string SidebarStatusPaused { get; set; }
        public string SidebarInfoFormat { get; set; }
        public string StatusActiveFormat { get; set; }

        // Clips View
        public string ClipsTitle { get; set; }
        public string ClipsOpenFolder { get; set; }
        public string ClipsEmpty { get; set; }
        public string ClipsPlay { get; set; }
        public string ClipsDelete { get; set; }
        public string ClipsCopyPath { get; set; }
        public string ClipsSearchPlaceholder { get; set; }
        public string ClipsSavingStatus { get; set; }
        public string ClipsSavingBtn { get; set; }

        // Video Settings
        public string VideoScreenTitle { get; set; }
        public string VideoScreenSub { get; set; }
        public string ScreenLabel { get; set; }
        public string ScreenPrimaryBadge { get; set; }
        public string ScreenPrimaryDefault { get; set; }
        public string VideoBufferTitle { get; set; }
        public string VideoBufferSub { get; set; }
        public string VideoDurationTitle { get; set; }
        public string VideoDurationSub { get; set; }
        public string VideoFpsTitle { get; set; }
        public string VideoFpsSub { get; set; }
        public string VideoBitrateTitle { get; set; }
        public string VideoBitrateSub { get; set; }
        public string VideoCursorTitle { get; set; }
        public string VideoCursorSub { get; set; }
        public string VideoFolderTitle { get; set; }
        public string VideoFolderSub { get; set; }
        public string VideoFolderBtn { get; set; }
        public string VideoEngineTitle { get; set; }
        public string VideoEngineSub { get; set; }
        public string VideoEngineDda { get; set; }
        public string VideoEngineGdi { get; set; }

        public string AdvancedModeTitle { get; set; }
        public string AdvancedModeSub { get; set; }
        public string CustomDurationHint { get; set; }
        public string CustomFpsHint { get; set; }
        public string CustomBitrateHint { get; set; }
        public string CustomHotkeyHint { get; set; }
        public string CustomVolumeHint { get; set; }

        // Audio Settings
        public string AudioPlaySoundTitle { get; set; }
        public string AudioPlaySoundSub { get; set; }
        public string AudioPresetTitle { get; set; }
        public string AudioPresetSub { get; set; }
        public string AudioTestBtn { get; set; }
        public string AudioCustomTitle { get; set; }
        public string AudioCustomSub { get; set; }
        public string AudioCustomBtn { get; set; }
        public string AudioSysVolTitle { get; set; }
        public string AudioSysVolSub { get; set; }
        public string AudioMicVolTitle { get; set; }
        public string AudioMicVolSub { get; set; }
        public string AudioMicDeviceTitle { get; set; }
        public string AudioMicDeviceSub { get; set; }
        public string AudioSeparateTracksTitle { get; set; }
        public string AudioSeparateTracksSub { get; set; }

        // Hotkeys Settings
        public string HotkeyTitle { get; set; }
        public string HotkeySub { get; set; }
        public string HotkeySecondaryTitle { get; set; }
        public string HotkeySecondarySub { get; set; }
        public string HotkeySecondaryKeyTitle { get; set; }
        public string HotkeySecondaryKeySub { get; set; }
        public string HotkeySecondaryDurationTitle { get; set; }
        public string HotkeySecondaryDurationSub { get; set; }
        public string HotkeyRegisterErrorTitle { get; set; }
        public string HotkeyRegisterErrorFormat { get; set; }

        // Storage Management
        public string StorageTitle { get; set; }
        public string StorageSub { get; set; }
        public string StorageLimitToggle { get; set; }
        public string StorageMaxSizeSub { get; set; }
        public string StorageAgeTitle { get; set; }
        public string StorageAgeSub { get; set; }
        public string StorageDisabled { get; set; }
        public string StorageDaysFormat { get; set; }

        // Trimmer
        public string ClipsTrimBtn { get; set; }
        public string TrimDialogTitle { get; set; }
        public string TrimStartLabel { get; set; }
        public string TrimEndLabel { get; set; }
        public string TrimSaveBtn { get; set; }
        public string TrimProcessing { get; set; }
        public string TrimCancelBtn { get; set; }
        public string TrimInvalidStart { get; set; }
        public string TrimInvalidEnd { get; set; }
        public string TrimError { get; set; }
        public string TrimSuccess { get; set; }

        // System Settings
        public string SystemLangTitle { get; set; }
        public string SystemLangSub { get; set; }
        public string SystemAutostartTitle { get; set; }
        public string SystemAutostartSub { get; set; }
        public string SystemStartMinTitle { get; set; }
        public string SystemStartMinSub { get; set; }
        public string SystemDesktopShortcutTitle { get; set; }
        public string SystemDesktopShortcutSub { get; set; }
        public string SystemStartMenuShortcutTitle { get; set; }
        public string SystemStartMenuShortcutSub { get; set; }
        public string SystemHudTitle { get; set; }
        public string SystemHudSub { get; set; }
        public string SystemThemeTitle { get; set; }
        public string SystemThemeSub { get; set; }
        public string ThemeDark { get; set; }
        public string ThemeLight { get; set; }

        // About Settings
        public string AboutVersionTitle { get; set; }
        public string AboutVersionSub { get; set; }
        public string AboutGpuTitle { get; set; }
        public string AboutGpuSub { get; set; }
        public string AboutAudioTitle { get; set; }
        public string AboutAudioSub { get; set; }
        public string AboutFootprintTitle { get; set; }
        public string AboutFootprintSub { get; set; }

        // Tray Menu
        public string TrayHeader { get; set; }
        public string TrayBufferActive { get; set; }
        public string TrayBufferPaused { get; set; }
        public string TraySaveClip { get; set; }
        public string TrayOpenFolder { get; set; }
        public string TrayPauseBuffer { get; set; }
        public string TrayResumeBuffer { get; set; }
        public string TraySettings { get; set; }
        public string TrayExit { get; set; }

        // Notifications
        public string HudTitleFormat { get; set; }
        public string HudSubtitle { get; set; }
        public string HudOpenBtn { get; set; }
        public string BalloonTitle { get; set; }
        public string BalloonSub { get; set; }

        // Additional UI & Details
        public string ClipsRevealBtn { get; set; }
        public string ClipsDeleteConfirm { get; set; }
        public string ClipsDeleteTitle { get; set; }

        public string SectionHeaderVideo { get; set; }
        public string SectionHeaderVideoSub { get; set; }
        public string SectionHeaderAudio { get; set; }
        public string SectionHeaderAudioSub { get; set; }
        public string SectionHeaderHotkeys { get; set; }
        public string SectionHeaderHotkeysSub { get; set; }
        public string SectionHeaderSystem { get; set; }
        public string SectionHeaderSystemSub { get; set; }

        public string VideoGpuTitle { get; set; }
        public string VideoGpuSub { get; set; }
        public string HotkeyGlobalTitle { get; set; }
        public string HotkeyGlobalSub { get; set; }
        public string HotkeyBadgeText { get; set; }
        public string SystemBufferActivityTitle { get; set; }
        public string SystemBufferActivitySub { get; set; }

        public string AudioMicDefault { get; set; }
        public string SoundPresetDefault { get; set; }
        public string SoundPresetShutter { get; set; }
        public string SoundPresetDing { get; set; }
        public string SoundPresetRetro { get; set; }
        public string SoundPresetCustom { get; set; }
        public string SoundCustomEmpty { get; set; }

        public string ToastClipSaved { get; set; }
        public string ToastPlayNow { get; set; }
        public string TooltipLightMode { get; set; }
        public string TooltipDarkMode { get; set; }
        public string TooltipMinimize { get; set; }
        public string TooltipClose { get; set; }
        public string FooterEscHint { get; set; }
    }

    public static class AppLocalization {
        private static readonly Dictionary<string, UiStrings> _dict = new Dictionary<string, UiStrings>(StringComparer.OrdinalIgnoreCase);

        static AppLocalization() {
            // 1. Polski
            _dict["pl"] = new UiStrings {
                NavClips = "Moje powtórki",
                NavVideo = "Wideo i bufor",
                NavAudio = "Dźwięk i mikser",
                NavHotkeys = "Skróty klawiszowe",
                NavSystem = "Ustawienia",
                NavAbout = "O programie",

                HeroHotkeyPrefix = "SKRÓT: ",
                HeroTitleFormat = "Zapisz ostatnie {0} sekund",
                HeroSubtitle = "Wciśnij klawisz skrótu w dowolnej grze lub na pulpicie. Nagrywanie z dźwiękiem działa w tle.",
                HeroButton = "Zapisz klip teraz",

                SidebarStatusActive = "Bufor aktywny",
                SidebarStatusPaused = "Bufor wstrzymany",
                SidebarInfoFormat = "Skrót: [{0}] • Bufor: {1}s",
                StatusActiveFormat = "Bufor aktywny ({0})",

                ClipsTitle = "Zapisane powtórki",
                ClipsOpenFolder = "Otwórz folder z klipami",
                ClipsEmpty = "Brak nagranych klipów. Wciśnij {0} podczas gry, aby zapisać powtórkę.",
                ClipsPlay = "Odtwórz",
                ClipsDelete = "Usuń",
                ClipsCopyPath = "Kopiuj ścieżkę",
                ClipsSearchPlaceholder = "Szukaj klipów...",
                ClipsSavingStatus = "Zapisywanie powtórki ({0}s)...",
                ClipsSavingBtn = "Zapisywanie...",

                VideoScreenTitle = "Monitor do przechwytywania",
                VideoScreenSub = "Wybierz ekran, z którego rejestrowane są powtórki.",
                ScreenLabel = "Ekran",
                ScreenPrimaryBadge = "Główny",
                ScreenPrimaryDefault = "Główny monitor systemowy",

                VideoBufferTitle = "Aktywny bufor w tle",
                VideoBufferSub = "Ciągły bufor kołowy działający w tle. Po wciśnięciu skrótu powtórka zapisuje się natychmiast.",
                VideoDurationTitle = "Długość powtórki (bufor)",
                VideoDurationSub = "Czas rejestrowany wstecz przy zapisie powtórki.",
                VideoFpsTitle = "Płynność nagrania (FPS)",
                VideoFpsSub = "Liczba klatek na sekundę dla przechwytywania wideo.",
                VideoBitrateTitle = "Jakość wideo (Bitrate)",
                VideoBitrateSub = "Przepływność strumienia wideo kodera GPU.",
                VideoCursorTitle = "Nagrywaj kursor myszy",
                VideoCursorSub = "Widoczność wskaźnika myszy na nagraniach powtórek.",
                VideoFolderTitle = "Folder zapisu powtórek",
                VideoFolderSub = "Katalog, w którym zapisywane są gotowe pliki MP4.",
                VideoFolderBtn = "Zmień folder...",
                VideoEngineTitle = "Silnik przechwytywania ekranu",
                VideoEngineSub = "DirectX DDA (akceleracja GPU z synchronizacją Hz) lub GDI Grab (zgodność z G-Sync)",
                VideoEngineDda = "DirectX DDA",
                VideoEngineGdi = "GDI Grab",

                AdvancedModeTitle = "Odblokuj ustawienia zaawansowane",
                AdvancedModeSub = "Zamienia suwaki i sztywne przyciski na pola tekstowe, w których możesz wpisać dowolne wartości FPS, bufora, bitrate oraz głośności.",
                CustomDurationHint = "Wpisz długość w sekundach (np. 10, 45, 90, 180s)",
                CustomFpsHint = "Wpisz dowolne FPS (np. 75, 144, 165, 240, 360)",
                CustomBitrateHint = "Wpisz bitrate w Mbps (np. 12, 20, 35, 50 Mbps)",
                CustomHotkeyHint = "Wpisz skrót (np. F7, F11, Alt+F10, Ctrl+Shift+S)",
                CustomVolumeHint = "Wpisz głośność w % (np. 50, 100, 150, 200, 300%)",

                AudioPlaySoundTitle = "Dźwięk potwierdzenia zapisu",
                AudioPlaySoundSub = "Krótki sygnał audio potwierdzający przechwycenie powtórki.",
                AudioPresetTitle = "Wybór profilu dźwiękowego",
                AudioPresetSub = "Wbudowane efekty dźwiękowe potwierdzające zapis powtórki.",
                AudioTestBtn = "Testuj dźwięk",
                AudioCustomTitle = "Własny plik audio",
                AudioCustomSub = "Wybierz własny plik .wav lub .mp3 do odtworzenia po zapisie klipu.",
                AudioCustomBtn = "Wybierz plik...",
                AudioSysVolTitle = "Głośność dźwięku z gry i systemu",
                AudioSysVolSub = "WASAPI 48kHz Loopback z domyślnego urządzenia wyjściowego.",
                AudioMicVolTitle = "Głośność mikrofonu",
                AudioMicVolSub = "Rejestrowanie Twojego głosu w czasie rzeczywistym.",
                AudioMicDeviceTitle = "Urządzenie mikrofonowe",
                AudioMicDeviceSub = "Wybierz mikrofon, który ma być nagrywany.",
                AudioSeparateTracksTitle = "Osobne ścieżki audio (Multi-track)",
                AudioSeparateTracksSub = "Zapisuj dźwięk z gry i mikrofon na oddzielnych ścieżkach w pliku MP4.",

                HotkeyTitle = "Klawisz zapisu powtórki",
                HotkeySub = "Globalny skrót klawiszowy działający we wszystkich grach pełnoekranowych.",
                HotkeySecondaryTitle = "Drugi skrót (Długi klip)",
                HotkeySecondarySub = "Dodatkowy skrót do zapisu dłuższej powtórki (np. całej rundy).",
                HotkeySecondaryKeyTitle = "Klawisz drugiego skrótu",
                HotkeySecondaryKeySub = "Wybierz skrót klawiszowy dla długiej powtórki.",
                HotkeySecondaryDurationTitle = "Długość drugiej powtórki",
                HotkeySecondaryDurationSub = "Czas bufora w sekundach dla drugiego skrótu klawiszowego.",
                HotkeyRegisterErrorTitle = "Rewind - Skrót klawiszowy",
                HotkeyRegisterErrorFormat = "Nie udało się zarejestrować skrótu {0}. Może być już używany przez inną aplikację.",

                StorageTitle = "Zarządzanie miejscem na dysku",
                StorageSub = "Automatyczne pilnowanie wolnej przestrzeni na dysku z powtórkami.",
                StorageLimitToggle = "Ogranicz rozmiar folderu powtórek",
                StorageMaxSizeSub = "Maksymalny łączny rozmiar folderu z powtórkami.",
                StorageAgeTitle = "Automatyczne usuwanie starych klipów",
                StorageAgeSub = "Usuwaj powtórki starsze niż określona liczba dni.",
                StorageDisabled = "Wyłączone",
                StorageDaysFormat = "{0} dni",

                ClipsTrimBtn = "Przytnij",
                TrimDialogTitle = "Szybkie przycinanie klipu",
                TrimStartLabel = "Początek (sekundy):",
                TrimEndLabel = "Koniec (sekundy):",
                TrimSaveBtn = "Zapisz przycięty klip",
                TrimProcessing = "Przycinanie...",
                TrimCancelBtn = "Anuluj",
                TrimInvalidStart = "Nieprawidłowy czas początku (musi być >= 0).",
                TrimInvalidEnd = "Czas końca musi być większy niż czas początku.",
                TrimError = "Błąd podczas przycinania pliku.",
                TrimSuccess = "Klip został pomyślnie przycięty!",

                SystemLangTitle = "Język aplikacji",
                SystemLangSub = "Wybierz język interfejsu programu Rewind.",
                SystemAutostartTitle = "Uruchamiaj z systemem Windows",
                SystemAutostartSub = "Automatyczne uruchamianie przy starcie komputera.",
                SystemStartMinTitle = "Uruchamiaj zminimalizowany",
                SystemStartMinSub = "Start programu bez otwierania okna, bezpośrednio w zasobniku.",
                SystemDesktopShortcutTitle = "Skrót na Pulpicie",
                SystemDesktopShortcutSub = "Utwórz lub usuń skrót Rewind na Pulpicie systemu Windows.",
                SystemStartMenuShortcutTitle = "Skrót w Menu Start",
                SystemStartMenuShortcutSub = "Dodaj Rewind do Menu Start oraz wyszukiwarki Windows.",
                SystemHudTitle = "Powiadomienie HUD po zapisie",
                SystemHudSub = "Dyskretny baner po zapisaniu powtórki z szybkim dostępem do pliku.",
                SystemThemeTitle = "Motyw interfejsu (Ciemny / Jasny)",
                SystemThemeSub = "Przełącz między ciemnym a jasnym stylem interfejsu.",
                ThemeDark = "Ciemny",
                ThemeLight = "Jasny",

                AboutVersionTitle = "Wersja aplikacji",
                AboutVersionSub = "Samodzielny plik all-in-one bez zewnętrznych zależności.",
                AboutGpuTitle = "Koder graficzny GPU",
                AboutGpuSub = "Automatyczne wykrywanie enkodera: NVENC, AMD AMF, Intel QSV lub x264.",
                AboutAudioTitle = "Silnik audio",
                AboutAudioSub = "WASAPI Loopback 48kHz Stereo + mikser mikrofonowy w czasie rzeczywistym.",
                AboutFootprintTitle = "Narzut zasobów na system",
                AboutFootprintSub = "Niskie zużycie procesora i pamięci dzięki sprzętowemu kodowaniu wideo.",

                TrayHeader = "Rewind v0.2",
                TrayBufferActive = "Bufor aktywny",
                TrayBufferPaused = "Bufor wstrzymany",
                TraySaveClip = "Zapisz powtórkę",
                TrayOpenFolder = "Otwórz folder z klipami",
                TrayPauseBuffer = "Wstrzymaj bufor",
                TrayResumeBuffer = "Wznów bufor",
                TraySettings = "Ustawienia Rewind",
                TrayExit = "Wyjdź z programu",

                HudTitleFormat = "Zapisano klip ({0}s)",
                HudSubtitle = "Powtórka gotowa w folderze klipów.",
                HudOpenBtn = "Otwórz folder",
                BalloonTitle = "Rewind gotowy w zasobniku",
                BalloonSub = "Bufor powtórek aktywny w tle. Wciśnij {0}, aby zapisać klip.",

                ClipsRevealBtn = "Folder",
                ClipsDeleteConfirm = "Czy na pewno chcesz usunąć klip {0}?",
                ClipsDeleteTitle = "Usuń klip",

                SectionHeaderVideo = "Wideo i bufor powtórek",
                SectionHeaderVideoSub = "Skonfiguruj ekran, długość powtórki, klatkaż oraz sprzętowy enkoder GPU.",
                SectionHeaderAudio = "Dźwięk i mikser audio",
                SectionHeaderAudioSub = "Konfiguracja nagrywania dźwięku z gry, mikrofonu oraz personalizacja dźwięku powtórki.",
                SectionHeaderHotkeys = "Skróty klawiszowe",
                SectionHeaderHotkeysSub = "Globalne klawisze wyzwalające natychmiastowe przechwycenie powtórki.",
                SectionHeaderSystem = "Ustawienia aplikacji",
                SectionHeaderSystemSub = "Tryb zaawansowany, personalizacja wyglądu, powiadomienia HUD oraz autostart.",

                VideoGpuTitle = "Sprzętowa akceleracja kodowania",
                VideoGpuSub = "Sprzętowy koder GPU odciąża procesor podczas nagrywania rozgrywki.",
                HotkeyGlobalTitle = "Tryb globalnego nasłuchu",
                HotkeyGlobalSub = "Skrót jest rejestrowany na poziomie systemu Windows za pośrednictwem RegisterHotKey.",
                HotkeyBadgeText = "Działa w każdej grze pełnoekranowej",
                SystemBufferActivityTitle = "Aktywność bufora w tle",
                SystemBufferActivitySub = "Możesz tymczasowo zatrzymać koder wideo, gdy nie planujesz zapisywać żadnych powtórek.",

                AudioMicDefault = "Domyślny mikrofon systemowy",
                SoundPresetDefault = "Rewind",
                SoundPresetShutter = "Migawka",
                SoundPresetDing = "Dzwonek",
                SoundPresetRetro = "Retro 8-bit",
                SoundPresetCustom = "Własny plik",
                SoundCustomEmpty = "Brak wybranego pliku",

                ToastClipSaved = "Klip został pomyślnie zapisany!",
                ToastPlayNow = "Odtwórz teraz",
                TooltipLightMode = "Przełącz na tryb jasny",
                TooltipDarkMode = "Przełącz na tryb ciemny",
                TooltipMinimize = "Zminimalizuj do zasobnika",
                TooltipClose = "Schowaj do zasobnika",
                FooterEscHint = "Wciśnij [Esc], aby schować do traya"
            };

            // 2. English
            _dict["en"] = new UiStrings {
                NavClips = "My Replays",
                NavVideo = "Video & Buffer",
                NavAudio = "Audio & Mixer",
                NavHotkeys = "Hotkeys",
                NavSystem = "Settings",
                NavAbout = "About Rewind",

                HeroHotkeyPrefix = "HOTKEY: ",
                HeroTitleFormat = "Save last {0} seconds",
                HeroSubtitle = "Press the hotkey in any game or desktop. Background capture runs continuously.",
                HeroButton = "Save Clip Now",

                SidebarStatusActive = "Buffer active",
                SidebarStatusPaused = "Buffer paused",
                SidebarInfoFormat = "Hotkey: [{0}] • Buffer: {1}s",
                StatusActiveFormat = "Buffer active ({0})",

                ClipsTitle = "Saved Replays",
                ClipsOpenFolder = "Open Clips Folder",
                ClipsEmpty = "No clips recorded yet. Press {0} during gameplay to capture a replay.",
                ClipsPlay = "Play",
                ClipsDelete = "Delete",
                ClipsCopyPath = "Copy Path",
                ClipsSearchPlaceholder = "Filter clips...",
                ClipsSavingStatus = "Saving replay ({0}s)...",
                ClipsSavingBtn = "Saving...",

                VideoScreenTitle = "Display to Capture",
                VideoScreenSub = "Select which monitor to record gameplay replays from.",
                ScreenLabel = "Display",
                ScreenPrimaryBadge = "Primary",
                ScreenPrimaryDefault = "Primary System Display",

                VideoBufferTitle = "Active background buffer",
                VideoBufferSub = "Continuous rolling buffer in the background. Clips save immediately on hotkey press.",
                VideoDurationTitle = "Replay buffer duration",
                VideoDurationSub = "Time window captured retrospectively when triggering clip.",
                VideoFpsTitle = "Capture Framerate (FPS)",
                VideoFpsSub = "Framerate for high-motion gameplay recording.",
                VideoBitrateTitle = "Video Bitrate",
                VideoBitrateSub = "Encoding bitrate for hardware GPU pipeline.",
                VideoCursorTitle = "Capture mouse cursor",
                VideoCursorSub = "Show mouse pointer on saved video clips.",
                VideoFolderTitle = "Clips destination folder",
                VideoFolderSub = "Directory where MP4 video replays are stored.",
                VideoFolderBtn = "Change Folder...",
                VideoEngineTitle = "Screen Capture Engine",
                VideoEngineSub = "DirectX DDA (GPU accelerated with native Hz sync) or GDI Grab (G-Sync safe)",
                VideoEngineDda = "DirectX DDA",
                VideoEngineGdi = "GDI Grab",

                AdvancedModeTitle = "Unlock Advanced Settings",
                AdvancedModeSub = "Replaces fixed buttons and sliders with custom text fields for arbitrary FPS, buffer duration, bitrate, and audio volume.",
                CustomDurationHint = "Enter duration in seconds (e.g. 10, 45, 90, 180s)",
                CustomFpsHint = "Enter custom FPS (e.g. 75, 144, 165, 240, 360)",
                CustomBitrateHint = "Enter bitrate in Mbps (e.g. 12, 20, 35, 50 Mbps)",
                CustomHotkeyHint = "Enter hotkey (e.g. F7, F11, Alt+F10, Ctrl+Shift+S)",
                CustomVolumeHint = "Enter volume in % (e.g. 50, 100, 150, 200, 300%)",

                AudioPlaySoundTitle = "Capture confirmation sound",
                AudioPlaySoundSub = "Short acoustic cue confirming a replay has been saved.",
                AudioPresetTitle = "Sound effect preset",
                AudioPresetSub = "Built-in sound presets played when a replay is saved.",
                AudioTestBtn = "Test Sound",
                AudioCustomTitle = "Custom audio file",
                AudioCustomSub = "Select your own .wav or .mp3 file to play when saving clips.",
                AudioCustomBtn = "Select file...",
                AudioSysVolTitle = "Game & system audio volume",
                AudioSysVolSub = "WASAPI 48kHz Loopback from your default output device.",
                AudioMicVolTitle = "Microphone volume",
                AudioMicVolSub = "Real-time microphone input captured alongside game audio.",
                AudioMicDeviceTitle = "Microphone device",
                AudioMicDeviceSub = "Select the microphone device to capture.",
                AudioSeparateTracksTitle = "Separate Audio Tracks (Multi-track)",
                AudioSeparateTracksSub = "Record game audio and microphone on independent tracks in the MP4 file.",

                HotkeyTitle = "Save replay hotkey",
                HotkeySub = "Global system-wide hotkey working across all full-screen games.",
                HotkeySecondaryTitle = "Secondary Hotkey (Long Clip)",
                HotkeySecondarySub = "Additional hotkey to capture a longer replay (e.g. an entire round).",
                HotkeySecondaryKeyTitle = "Secondary Hotkey Key",
                HotkeySecondaryKeySub = "Choose the hotkey for saving a longer replay.",
                HotkeySecondaryDurationTitle = "Secondary Replay Duration",
                HotkeySecondaryDurationSub = "Buffer duration in seconds for the secondary hotkey.",
                HotkeyRegisterErrorTitle = "Rewind - Hotkey",
                HotkeyRegisterErrorFormat = "Could not register hotkey {0}. It may already be in use by another application.",

                StorageTitle = "Storage Manager",
                StorageSub = "Automatically manage disk space for saved replays.",
                StorageLimitToggle = "Limit Replays Folder Size",
                StorageMaxSizeSub = "Maximum total size of the replays folder.",
                StorageAgeTitle = "Auto-delete Old Clips",
                StorageAgeSub = "Delete replays older than a specified number of days.",
                StorageDisabled = "Disabled",
                StorageDaysFormat = "{0} days",

                ClipsTrimBtn = "Trim",
                TrimDialogTitle = "Quick Clip Trimmer",
                TrimStartLabel = "Start (seconds):",
                TrimEndLabel = "End (seconds):",
                TrimSaveBtn = "Save Trimmed Clip",
                TrimProcessing = "Trimming...",
                TrimCancelBtn = "Cancel",
                TrimInvalidStart = "Invalid start time (must be >= 0).",
                TrimInvalidEnd = "End time must be greater than start time.",
                TrimError = "Error while trimming clip file.",
                TrimSuccess = "Clip trimmed successfully!",

                SystemLangTitle = "Application Language",
                SystemLangSub = "Select the user interface language for Rewind.",
                SystemAutostartTitle = "Start with Windows",
                SystemAutostartSub = "Automatically launch Rewind on system boot.",
                SystemStartMinTitle = "Start minimized",
                SystemStartMinSub = "Launch silently directly into the system tray without opening window.",
                SystemDesktopShortcutTitle = "Desktop shortcut",
                SystemDesktopShortcutSub = "Create or remove the Rewind shortcut on your Windows Desktop.",
                SystemStartMenuShortcutTitle = "Start Menu shortcut",
                SystemStartMenuShortcutSub = "Add Rewind to the Start Menu and Windows Search.",
                SystemHudTitle = "HUD overlay notification",
                SystemHudSub = "Non-activating discreet toast banner displayed upon saving clips.",
                SystemThemeTitle = "Interface Theme (Dark / Light)",
                SystemThemeSub = "Switch between dark and light interface styles.",
                ThemeDark = "Dark",
                ThemeLight = "Light",

                AboutVersionTitle = "Application Version",
                AboutVersionSub = "Self-contained standalone executable with zero external dependencies.",
                AboutGpuTitle = "Hardware GPU Encoder",
                AboutGpuSub = "Auto-detected hardware encoder: NVENC, AMD AMF, Intel QSV, or x264.",
                AboutAudioTitle = "Audio Engine",
                AboutAudioSub = "WASAPI Studio 48kHz Stereo Loopback with real-time mic mixer.",
                AboutFootprintTitle = "System Resource Overhead",
                AboutFootprintSub = "Low CPU and memory usage powered by hardware video encoding.",

                TrayHeader = "Rewind v0.2",
                TrayBufferActive = "Buffer active",
                TrayBufferPaused = "Buffer paused",
                TraySaveClip = "Save Replay",
                TrayOpenFolder = "Open Clips Folder",
                TrayPauseBuffer = "Pause Buffer",
                TrayResumeBuffer = "Resume Buffer",
                TraySettings = "Rewind Settings",
                TrayExit = "Exit Rewind",

                HudTitleFormat = "Clip Saved ({0}s)",
                HudSubtitle = "Replay is ready in your clips folder.",
                HudOpenBtn = "Open Folder",
                BalloonTitle = "Rewind active in system tray",
                BalloonSub = "Replay buffer running in background. Press {0} to save a clip.",

                ClipsRevealBtn = "Folder",
                ClipsDeleteConfirm = "Are you sure you want to delete clip {0}?",
                ClipsDeleteTitle = "Delete Clip",

                SectionHeaderVideo = "Video & Buffer Settings",
                SectionHeaderVideoSub = "Configure display, replay length, framerate, and GPU hardware encoder.",
                SectionHeaderAudio = "Audio & Mixer Settings",
                SectionHeaderAudioSub = "Configure game audio loopback, microphone input, and replay sound effects.",
                SectionHeaderHotkeys = "Hotkeys & Shortcuts",
                SectionHeaderHotkeysSub = "Global key combinations to trigger instant replay clips.",
                SectionHeaderSystem = "App Settings",
                SectionHeaderSystemSub = "Advanced mode, theme appearance, gaming HUD toast, and Windows autostart.",

                VideoGpuTitle = "Hardware-accelerated encoding",
                VideoGpuSub = "Hardware GPU encoding offloads the CPU during gameplay capture.",
                HotkeyGlobalTitle = "Global hook mode",
                HotkeyGlobalSub = "Shortcut is registered system-wide across all full-screen applications.",
                HotkeyBadgeText = "Active in all fullscreen games",
                SystemBufferActivityTitle = "Background buffer state",
                SystemBufferActivitySub = "Temporarily pause video capture when you do not intend to record clips.",

                AudioMicDefault = "Default system microphone",
                SoundPresetDefault = "Rewind",
                SoundPresetShutter = "Shutter",
                SoundPresetDing = "Chime",
                SoundPresetRetro = "Retro 8-bit",
                SoundPresetCustom = "Custom file",
                SoundCustomEmpty = "No file selected",

                ToastClipSaved = "Replay clip saved successfully!",
                ToastPlayNow = "Play now",
                TooltipLightMode = "Switch to Light Mode",
                TooltipDarkMode = "Switch to Dark Mode",
                TooltipMinimize = "Minimize to tray",
                TooltipClose = "Hide to tray",
                FooterEscHint = "Press [Esc] to minimize to tray"
            };

            // 3. Deutsch
            _dict["de"] = new UiStrings {
                NavClips = "Meine Replays",
                NavVideo = "Video & Puffer",
                NavAudio = "Audio & Mixer",
                NavHotkeys = "Tastenkombinationen",
                NavSystem = "Einstellungen",
                NavAbout = "Über Rewind",

                HeroHotkeyPrefix = "TASTE: ",
                HeroTitleFormat = "Letzte {0} Sekunden speichern",
                HeroSubtitle = "Drücken Sie die Tastenkombination im Spiel. Die Aufnahme läuft geräuschlos im Hintergrund.",
                HeroButton = "Clip jetzt speichern",

                SidebarStatusActive = "Puffer aktiv",
                SidebarStatusPaused = "Puffer pausiert",
                SidebarInfoFormat = "Taste: [{0}] • Puffer: {1}s",
                StatusActiveFormat = "Puffer aktiv ({0})",

                ClipsTitle = "Gespeicherte Replays",
                ClipsOpenFolder = "Ordner öffnen",
                ClipsEmpty = "Noch keine Clips vorhanden. Drücken Sie {0} im Spiel.",
                ClipsPlay = "Abspielen",
                ClipsDelete = "Löschen",
                ClipsCopyPath = "Pfad kopieren",
                ClipsSearchPlaceholder = "Clips filtern...",
                ClipsSavingStatus = "Replay wird gespeichert ({0}s)...",
                ClipsSavingBtn = "Speichert...",

                VideoScreenTitle = "Aufzunehmender Bildschirm",
                VideoScreenSub = "Wählen Sie den Monitor für Spielaufnahmen aus.",
                ScreenLabel = "Bildschirm",
                ScreenPrimaryBadge = "Haupt",
                ScreenPrimaryDefault = "Primärer Systembildschirm",

                VideoBufferTitle = "Aktiver Hintergrundpuffer",
                VideoBufferSub = "Kontinuierlicher Ringpuffer im Hintergrund. Clips werden per Hotkey sofort gespeichert.",
                VideoDurationTitle = "Pufferdauer (Replay)",
                VideoDurationSub = "Rückwirkend aufgenommene Zeitdauer beim Speichern.",
                VideoFpsTitle = "Bildwiederholrate (FPS)",
                VideoFpsSub = "Bildrate für die flüssige Spielaufnahme.",
                VideoBitrateTitle = "Video-Bitrate",
                VideoBitrateSub = "Kodierungs-Bitrate für den GPU-Hardware-Encoder.",
                VideoCursorTitle = "Mauszeiger aufnehmen",
                VideoCursorSub = "Mauszeiger in den gespeicherten Clips anzeigen.",
                VideoFolderTitle = "Speicherordner für Clips",
                VideoFolderSub = "Verzeichnis für MP4-Videodateien.",
                VideoFolderBtn = "Ordner ändern...",
                VideoEngineTitle = "Bildschirmaufnahme-Engine",
                VideoEngineSub = "DirectX DDA (GPU-beschleunigt mit Hz-Synchronisation) oder GDI Grab",
                VideoEngineDda = "DirectX DDA",
                VideoEngineGdi = "GDI Grab",

                AdvancedModeTitle = "Erweiterte Einstellungen freischalten",
                AdvancedModeSub = "Ersetzt feste Tasten und Schieberegler durch Textfelder für beliebige FPS-, Puffer-, Bitrate- und Lautstärkewerte.",
                CustomDurationHint = "Dauer in Sekunden eingeben (z. B. 10, 45, 90, 180s)",
                CustomFpsHint = "Beliebige FPS eingeben (z. B. 75, 144, 165, 240, 360)",
                CustomBitrateHint = "Bitrate in Mbps eingeben (z. B. 12, 20, 35, 50 Mbps)",
                CustomHotkeyHint = "Hotkey eingeben (z. B. F7, F11, Alt+F10, Ctrl+Shift+S)",
                CustomVolumeHint = "Lautstärke in % eingeben (z. B. 50, 100, 150, 200, 300%)",

                AudioPlaySoundTitle = "Bestätigungston beim Speichern",
                AudioPlaySoundSub = "Kurzer Ton zur Bestätigung der Clip-Aufnahme.",
                AudioPresetTitle = "Soundeffekt-Profil",
                AudioPresetSub = "Integrierte Soundeffekte zur Bestätigung gespeicherter Clips.",
                AudioTestBtn = "Ton testen",
                AudioCustomTitle = "Eigene Audiodatei",
                AudioCustomSub = "Wählen Sie eine .wav- oder .mp3-Datei aus.",
                AudioCustomBtn = "Datei wählen...",
                AudioSysVolTitle = "Spiel- und Systemlautstärke",
                AudioSysVolSub = "WASAPI 48kHz Loopback vom Standard-Ausgabegerät.",
                AudioMicVolTitle = "Mikrofonlautstärke",
                AudioMicVolSub = "Echtzeit-Mikrofonaufnahme neben dem Spielton.",
                AudioMicDeviceTitle = "Mikrofon-Gerät",
                AudioMicDeviceSub = "Wählen Sie das aufzunehmende Mikrofon.",
                AudioSeparateTracksTitle = "Getrennte Audiospuren (Multi-Track)",
                AudioSeparateTracksSub = "Spielton und Mikrofon auf separaten Spuren in der MP4-Datei speichern.",

                HotkeyTitle = "Tastenkombination zum Speichern",
                HotkeySub = "Globaler Hotkey funktioniert in allen Vollbildspielen.",
                HotkeySecondaryTitle = "Zweiter Hotkey (Langer Clip)",
                HotkeySecondarySub = "Zusätzlicher Hotkey für längere Wiederholungen (z. B. eine ganze Runde).",
                HotkeySecondaryKeyTitle = "Taste für zweiten Hotkey",
                HotkeySecondaryKeySub = "Wähle die Tastenkombination für die lange Wiederholung.",
                HotkeySecondaryDurationTitle = "Dauer der zweiten Wiederholung",
                HotkeySecondaryDurationSub = "Pufferzeit in Sekunden für den zweiten Hotkey.",
                HotkeyRegisterErrorTitle = "Rewind - Hotkey",
                HotkeyRegisterErrorFormat = "Hotkey {0} konnte nicht registriert werden. Möglicherweise wird er bereits von einer anderen Anwendung verwendet.",

                StorageTitle = "Speicherplatzverwaltung",
                StorageSub = "Automatisches Verwalten des Speicherplatzes für Clips.",
                StorageLimitToggle = "Ordnergröße für Clips begrenzen",
                StorageMaxSizeSub = "Maximale Gesamtgröße des Replay-Ordners.",
                StorageAgeTitle = "Alte Clips automatisch löschen",
                StorageAgeSub = "Clips löschen, die älter als eine bestimmte Anzahl Tage sind.",
                StorageDisabled = "Deaktiviert",
                StorageDaysFormat = "{0} Tage",

                ClipsTrimBtn = "Zuschneiden",
                TrimDialogTitle = "Clip schnell zuschneiden",
                TrimStartLabel = "Start (Sekunden):",
                TrimEndLabel = "Ende (Sekunden):",
                TrimSaveBtn = "Zugeschnittenen Clip speichern",
                TrimProcessing = "Wird zugeschnitten...",
                TrimCancelBtn = "Abbrechen",
                TrimInvalidStart = "Ungültige Startzeit (muss >= 0 sein).",
                TrimInvalidEnd = "Die Endzeit muss größer als die Startzeit sein.",
                TrimError = "Fehler beim Zuschneiden der Datei.",
                TrimSuccess = "Clip erfolgreich zugeschnitten!",

                SystemLangTitle = "Sprache der Anwendung",
                SystemLangSub = "Wählen Sie die Benutzeroberflächensprache für Rewind.",
                SystemAutostartTitle = "Mit Windows starten",
                SystemAutostartSub = "Rewind beim Hochfahren des Computers automatisch starten.",
                SystemStartMinTitle = "Minimiert starten",
                SystemStartMinSub = "Direkt im Infobereich starten ohne Fenster zu öffnen.",
                SystemDesktopShortcutTitle = "Desktop-Verknüpfung",
                SystemDesktopShortcutSub = "Rewind-Verknüpfung auf dem Windows-Desktop erstellen oder entfernen.",
                SystemStartMenuShortcutTitle = "Startmenü-Verknüpfung",
                SystemStartMenuShortcutSub = "Rewind zum Startmenü und zur Windows-Suche hinzufügen.",
                SystemHudTitle = "HUD-Benachrichtigung",
                SystemHudSub = "Dezentes Overlay nach dem Speichern eines Clips.",
                SystemThemeTitle = "Design (Dunkel / Hell)",
                SystemThemeSub = "Umschalten zwischen dunklem und hellem Modus.",
                ThemeDark = "Dunkel",
                ThemeLight = "Hell",

                AboutVersionTitle = "Anwendungsversion",
                AboutVersionSub = "Eigenständige All-in-One-Anwendung ohne externe Abhängigkeiten.",
                AboutGpuTitle = "GPU-Hardware-Encoder",
                AboutGpuSub = "Automatisch erkannter Encoder: NVENC, AMD AMF, Intel QSV oder x264.",
                AboutAudioTitle = "Audiosystem",
                AboutAudioSub = "WASAPI 48kHz Stereo Loopback mit Echtzeit-Mischer.",
                AboutFootprintTitle = "Ressourcenverbrauch",
                AboutFootprintSub = "Geringe CPU- und Speicherauslastung dank Hardware-Videocodierung.",

                TrayHeader = "Rewind v0.2",
                TrayBufferActive = "Puffer aktiv",
                TrayBufferPaused = "Puffer pausiert",
                TraySaveClip = "Replay speichern",
                TrayOpenFolder = "Ordner öffnen",
                TrayPauseBuffer = "Puffer pausieren",
                TrayResumeBuffer = "Puffer fortsetzen",
                TraySettings = "Rewind Einstellungen",
                TrayExit = "Beenden",

                HudTitleFormat = "Clip gespeichert ({0}s)",
                HudSubtitle = "Replay im Ordner verfügbar.",
                HudOpenBtn = "Ordner öffnen",
                BalloonTitle = "Rewind im Infobereich bereit",
                BalloonSub = "Puffer aktiv. Drücken Sie {0}, um einen Clip zu speichern.",

                ClipsRevealBtn = "Ordner",
                ClipsDeleteConfirm = "Möchten Sie den Clip {0} wirklich löschen?",
                ClipsDeleteTitle = "Clip löschen",

                SectionHeaderVideo = "Video & Puffer-Einstellungen",
                SectionHeaderVideoSub = "Konfigurieren Sie Bildschirm, Pufferdauer, Bildrate und GPU-Encoder.",
                SectionHeaderAudio = "Audio & Mixer-Einstellungen",
                SectionHeaderAudioSub = "Spielsound, Mikrofoneingang und Bestätigungstöne einrichten.",
                SectionHeaderHotkeys = "Tastatur-Hotkeys",
                SectionHeaderHotkeysSub = "Globale Tasten zum sofortigen Auslösen von Replays.",
                SectionHeaderSystem = "System, Design & Autostart",
                SectionHeaderSystemSub = "Erscheinungsbild, HUD-Overlay und Windows-Autostart anpassen.",

                VideoGpuTitle = "Hardwarebeschleunigte Codierung",
                VideoGpuSub = "Der GPU-Encoder entlastet die CPU während der Spielaufnahme.",
                HotkeyGlobalTitle = "Globaler Tastatur-Hook",
                HotkeyGlobalSub = "Der Hotkey ist systemweit in allen Vollbildanwendungen registriert.",
                HotkeyBadgeText = "Funktioniert in allen Vollbildspielen",
                SystemBufferActivityTitle = "Puffer-Hintergrundaktivität",
                SystemBufferActivitySub = "Pausieren Sie den Video-Encoder, wenn keine Aufnahmen benötigt werden.",

                AudioMicDefault = "Standard-Systemmikrofon",
                SoundPresetDefault = "Rewind",
                SoundPresetShutter = "Verschluss",
                SoundPresetDing = "Glocke",
                SoundPresetRetro = "Retro 8-Bit",
                SoundPresetCustom = "Eigene Datei",
                SoundCustomEmpty = "Keine Datei ausgewählt",

                ToastClipSaved = "Clip erfolgreich gespeichert!",
                ToastPlayNow = "Jetzt abspielen",
                TooltipLightMode = "Zu hellem Modus wechseln",
                TooltipDarkMode = "Zu dunklem Modus wechseln",
                TooltipMinimize = "In den Infobereich minimieren",
                TooltipClose = "In den Infobereich ausblenden",
                FooterEscHint = "Drücken Sie [Esc], um ins Tray zu minimieren"
            };

            // 4. Español
            _dict["es"] = new UiStrings {
                NavClips = "Mis Repeticiones",
                NavVideo = "Vídeo y Búfer",
                NavAudio = "Audio y Mezclador",
                NavHotkeys = "Atajos de Teclado",
                NavSystem = "Ajustes",
                NavAbout = "Acerca de Rewind",

                HeroHotkeyPrefix = "ATAJO: ",
                HeroTitleFormat = "Guardar últimos {0} segundos",
                HeroSubtitle = "Presiona el atajo en cualquier juego o escritorio. La captura en segundo plano funciona de forma continua.",
                HeroButton = "Guardar clip ahora",

                SidebarStatusActive = "Búfer activo",
                SidebarStatusPaused = "Búfer en pausa",
                SidebarInfoFormat = "Atajo: [{0}] • Búfer: {1}s",
                StatusActiveFormat = "Búfer activo ({0})",

                ClipsTitle = "Repeticiones Guardadas",
                ClipsOpenFolder = "Abrir carpeta de clips",
                ClipsEmpty = "Aún no hay clips guardados. Presiona {0} en el juego.",
                ClipsPlay = "Reproducir",
                ClipsDelete = "Eliminar",
                ClipsCopyPath = "Copiar ruta",
                ClipsSearchPlaceholder = "Filtrar clips...",
                ClipsSavingStatus = "Guardando repetición ({0}s)...",
                ClipsSavingBtn = "Guardando...",

                VideoScreenTitle = "Pantalla para capturar",
                VideoScreenSub = "Selecciona qué monitor grabar en partidas.",
                ScreenLabel = "Pantalla",
                ScreenPrimaryBadge = "Principal",
                ScreenPrimaryDefault = "Pantalla principal del sistema",

                VideoBufferTitle = "Búfer activo en segundo plano",
                VideoBufferSub = "Búfer circular continuo en segundo plano. Los clips se guardan al instante con el atajo.",
                VideoDurationTitle = "Duración de la repetición",
                VideoDurationSub = "Tiempo capturado hacia atrás al pulsar el atajo.",
                VideoFpsTitle = "Fotogramas por segundo (FPS)",
                VideoFpsSub = "Fluidez para grabación de juegos.",
                VideoBitrateTitle = "Bitrate de vídeo",
                VideoBitrateSub = "Tasa de bits para el codificador GPU por hardware.",
                VideoCursorTitle = "Capturar cursor del ratón",
                VideoCursorSub = "Mostrar el puntero del ratón en las repeticiones.",
                VideoFolderTitle = "Carpeta de destino de clips",
                VideoFolderSub = "Directorio donde se guardan los archivos MP4.",
                VideoFolderBtn = "Cambiar carpeta...",
                VideoEngineTitle = "Motor de captura de pantalla",
                VideoEngineSub = "DirectX DDA (acelerado por GPU con sincronización Hz) o GDI Grab",
                VideoEngineDda = "DirectX DDA",
                VideoEngineGdi = "GDI Grab",

                AdvancedModeTitle = "Desbloquear ajustes avanzados",
                AdvancedModeSub = "Sustituye los botones y controles por campos de texto para escribir cualquier valor de FPS, búfer, bitrate y volumen.",
                CustomDurationHint = "Introduce la duración en segundos (ej. 10, 45, 90, 180s)",
                CustomFpsHint = "Introduce FPS personalizados (ej. 75, 144, 165, 240, 360)",
                CustomBitrateHint = "Introduce bitrate en Mbps (ej. 12, 20, 35, 50 Mbps)",
                CustomHotkeyHint = "Introduce atajo (ej. F7, F11, Alt+F10, Ctrl+Shift+S)",
                CustomVolumeHint = "Introduce el volumen en % (ej. 50, 100, 150, 200, 300%)",

                AudioPlaySoundTitle = "Sonido de confirmación",
                AudioPlaySoundSub = "Señal de audio que confirma la captura del clip.",
                AudioPresetTitle = "Perfil de efecto de sonido",
                AudioPresetSub = "Efectos de sonido integrados al guardar una repetición.",
                AudioTestBtn = "Probar sonido",
                AudioCustomTitle = "Archivo de audio personalizado",
                AudioCustomSub = "Selecciona un archivo .wav o .mp3 propio.",
                AudioCustomBtn = "Seleccionar archivo...",
                AudioSysVolTitle = "Volumen del juego y sistema",
                AudioSysVolSub = "WASAPI 48kHz Loopback desde el dispositivo predeterminado.",
                AudioMicVolTitle = "Volumen del micrófono",
                AudioMicVolSub = "Entrada de micrófono en tiempo real.",
                AudioMicDeviceTitle = "Dispositivo de micrófono",
                AudioMicDeviceSub = "Elige el micrófono que deseas capturar.",
                AudioSeparateTracksTitle = "Pistas de audio separadas (Multi-pista)",
                AudioSeparateTracksSub = "Graba el sonido del juego y el micrófono en pistas independientes en el archivo MP4.",

                HotkeyTitle = "Atajo para guardar repetición",
                HotkeySub = "Atajo global activo en todos los juegos a pantalla completa.",
                HotkeySecondaryTitle = "Atajo secundario (Clip largo)",
                HotkeySecondarySub = "Atajo adicional para capturar una repetición más larga (ej. una ronda entera).",
                HotkeySecondaryKeyTitle = "Tecla de atajo secundario",
                HotkeySecondaryKeySub = "Selecciona la tecla de acceso rápido para repeticiones largas.",
                HotkeySecondaryDurationTitle = "Duración de repetición secundaria",
                HotkeySecondaryDurationSub = "Tiempo de búfer en segundos para el atajo secundario.",
                HotkeyRegisterErrorTitle = "Rewind - Atajo",
                HotkeyRegisterErrorFormat = "No se pudo registrar el atajo {0}. Puede que ya esté en uso por otra aplicación.",

                StorageTitle = "Gestión de almacenamiento",
                StorageSub = "Control automático del espacio en disco para repeticiones.",
                StorageLimitToggle = "Limitar tamaño de la carpeta de clips",
                StorageMaxSizeSub = "Tamaño total máximo de la carpeta de clips.",
                StorageAgeTitle = "Eliminar clips antiguos",
                StorageAgeSub = "Eliminar repeticiones anteriores al número de días indicado.",
                StorageDisabled = "Desactivado",
                StorageDaysFormat = "{0} días",

                ClipsTrimBtn = "Recortar",
                TrimDialogTitle = "Recorte rápido de clip",
                TrimStartLabel = "Inicio (segundos):",
                TrimEndLabel = "Fin (segundos):",
                TrimSaveBtn = "Guardar clip recortado",
                TrimProcessing = "Recortando...",
                TrimCancelBtn = "Cancelar",
                TrimInvalidStart = "Hora de inicio no válida (debe ser >= 0).",
                TrimInvalidEnd = "La hora de finalización debe ser posterior a la de inicio.",
                TrimError = "Error al recortar el archivo.",
                TrimSuccess = "¡Clip recortado correctamente!",

                SystemLangTitle = "Idioma de la aplicación",
                SystemLangSub = "Selecciona el idioma de la interfaz de Rewind.",
                SystemAutostartTitle = "Iniciar con Windows",
                SystemAutostartSub = "Iniciar Rewind automáticamente al encender el PC.",
                SystemStartMinTitle = "Iniciar minimizado",
                SystemStartMinSub = "Iniciar directamente en la bandeja sin abrir la ventana.",
                SystemDesktopShortcutTitle = "Acceso directo en Escritorio",
                SystemDesktopShortcutSub = "Crear o eliminar el acceso directo de Rewind en el Escritorio.",
                SystemStartMenuShortcutTitle = "Acceso en Menú Inicio",
                SystemStartMenuShortcutSub = "Añadir Rewind al Menú Inicio y la búsqueda de Windows.",
                SystemHudTitle = "Notificación HUD en pantalla",
                SystemHudSub = "Aviso discreto sin robar foco al guardar un clip.",
                SystemThemeTitle = "Tema visual (Oscuro / Claro)",
                SystemThemeSub = "Cambiar entre modo oscuro y modo claro.",
                ThemeDark = "Oscuro",
                ThemeLight = "Claro",

                AboutVersionTitle = "Versión de la aplicación",
                AboutVersionSub = "Archivo único independiente sin dependencias externas.",
                AboutGpuTitle = "Codificador GPU por hardware",
                AboutGpuSub = "Codificador detectado automáticamente: NVENC, AMD AMF, Intel QSV o x264.",
                AboutAudioTitle = "Motor de audio",
                AboutAudioSub = "WASAPI 48kHz Estéreo con mezclador en tiempo real.",
                AboutFootprintTitle = "Consumo de recursos",
                AboutFootprintSub = "Bajo uso de CPU y memoria gracias a la codificación por hardware.",

                TrayHeader = "Rewind v0.2",
                TrayBufferActive = "Búfer activo",
                TrayBufferPaused = "Búfer en pausa",
                TraySaveClip = "Guardar repetición",
                TrayOpenFolder = "Abrir carpeta de clips",
                TrayPauseBuffer = "Pausar búfer",
                TrayResumeBuffer = "Reanudar búfer",
                TraySettings = "Ajustes de Rewind",
                TrayExit = "Salir",

                HudTitleFormat = "Clip guardado ({0}s)",
                HudSubtitle = "Repetición lista en la carpeta de clips.",
                HudOpenBtn = "Abrir carpeta",
                BalloonTitle = "Rewind listo en la bandeja",
                BalloonSub = "Búfer activo. Presiona {0} para guardar una repetición.",

                ClipsRevealBtn = "Carpeta",
                ClipsDeleteConfirm = "¿Seguro que quieres eliminar el clip {0}?",
                ClipsDeleteTitle = "Eliminar clip",

                SectionHeaderVideo = "Ajustes de vídeo y búfer",
                SectionHeaderVideoSub = "Configura pantalla, duración, fotogramas y codificador GPU.",
                SectionHeaderAudio = "Ajustes de audio y mezclador",
                SectionHeaderAudioSub = "Configura el sonido del juego, micrófono y avisos acústicos.",
                SectionHeaderHotkeys = "Atajos de teclado",
                SectionHeaderHotkeysSub = "Combinaciones globales para capturar clips al instante.",
                SectionHeaderSystem = "Sistema, apariencia e inicio",
                SectionHeaderSystemSub = "Personaliza el tema, aviso HUD e inicio automático con Windows.",

                VideoGpuTitle = "Aceleración de codificación por hardware",
                VideoGpuSub = "El codificador GPU reduce la carga de la CPU durante la grabación.",
                HotkeyGlobalTitle = "Modo de captura global",
                HotkeyGlobalSub = "El atajo está registrado a nivel del sistema para todos los juegos.",
                HotkeyBadgeText = "Funciona en cualquier juego a pantalla completa",
                SystemBufferActivityTitle = "Actividad del búfer en segundo plano",
                SystemBufferActivitySub = "Pausa temporalmente el codificador de vídeo cuando no desees grabar.",

                AudioMicDefault = "Micrófono predeterminado del sistema",
                SoundPresetDefault = "Rewind",
                SoundPresetShutter = "Obturador",
                SoundPresetDing = "Campana",
                SoundPresetRetro = "Retro 8-bit",
                SoundPresetCustom = "Archivo propio",
                SoundCustomEmpty = "Ningún archivo seleccionado",

                ToastClipSaved = "¡Clip guardado con éxito!",
                ToastPlayNow = "Reproducir ahora",
                TooltipLightMode = "Cambiar a modo claro",
                TooltipDarkMode = "Cambiar a modo oscuro",
                TooltipMinimize = "Minimizar a la bandeja",
                TooltipClose = "Ocultar en la bandeja",
                FooterEscHint = "Presiona [Esc] para ocultar en la bandeja"
            };

            // 5. Français
            _dict["fr"] = new UiStrings {
                NavClips = "Mes Rediffusions",
                NavVideo = "Vidéo & Mémoire",
                NavAudio = "Audio & Mixeur",
                NavHotkeys = "Raccourcis",
                NavSystem = "Paramètres",
                NavAbout = "À propos de Rewind",

                HeroHotkeyPrefix = "RACCOURCI : ",
                HeroTitleFormat = "Sauvegarder les {0} dernières secondes",
                HeroSubtitle = "Appuyez sur le raccourci dans n'importe quel jeu. La capture tourne en continu en arrière-plan.",
                HeroButton = "Sauvegarder le clip",

                SidebarStatusActive = "Mémoire active",
                SidebarStatusPaused = "Mémoire en pause",
                SidebarInfoFormat = "Raccourci : [{0}] • Mémoire : {1}s",
                StatusActiveFormat = "Mémoire active ({0})",

                ClipsTitle = "Rediffusions Enregistrées",
                ClipsOpenFolder = "Ouvrir le dossier",
                ClipsEmpty = "Aucun clip enregistré pour le moment. Appuyez sur {0} en jeu.",
                ClipsPlay = "Lire",
                ClipsDelete = "Supprimer",
                ClipsCopyPath = "Copier le chemin",
                ClipsSearchPlaceholder = "Filtrer les clips...",
                ClipsSavingStatus = "Enregistrement ({0}s)...",
                ClipsSavingBtn = "Enregistrement...",

                VideoScreenTitle = "Écran à capturer",
                VideoScreenSub = "Sélectionnez le moniteur à enregistrer pour les replays.",
                ScreenLabel = "Écran",
                ScreenPrimaryBadge = "Principal",
                ScreenPrimaryDefault = "Écran principal du système",

                VideoBufferTitle = "Tampon actif en arrière-plan",
                VideoBufferSub = "Tampon circulaire continu en arrière-plan. Les clips sont enregistrés dès l'appui sur le raccourci.",
                VideoDurationTitle = "Durée de rediffusion",
                VideoDurationSub = "Période enregistrée rétrospectivement lors de la capture.",
                VideoFpsTitle = "Images par seconde (FPS)",
                VideoFpsSub = "Fluidité d'enregistrement pour les jeux rapides.",
                VideoBitrateTitle = "Débit vidéo (Bitrate)",
                VideoBitrateSub = "Débit d'encodage pour le GPU matériel.",
                VideoCursorTitle = "Capturer le curseur",
                VideoCursorSub = "Afficher le curseur de la souris dans les clips.",
                VideoFolderTitle = "Dossier de destination",
                VideoFolderSub = "Répertoire où sont sauvegardés les fichiers MP4.",
                VideoFolderBtn = "Changer de dossier...",
                VideoEngineTitle = "Moteur de capture d'écran",
                VideoEngineSub = "DirectX DDA (accélération GPU avec synchronisation Hz) ou GDI Grab",
                VideoEngineDda = "DirectX DDA",
                VideoEngineGdi = "GDI Grab",

                AdvancedModeTitle = "Déverrouiller les paramètres avancés",
                AdvancedModeSub = "Remplace les sélecteurs fixes par des champs de texte pour saisir n'importe quel FPS, durée, débit et volume.",
                CustomDurationHint = "Entrez la durée en secondes (ex. 10, 45, 90, 180s)",
                CustomFpsHint = "Entrez des FPS personnalisés (ex. 75, 144, 165, 240, 360)",
                CustomBitrateHint = "Entrez le débit en Mbps (ex. 12, 20, 35, 50 Mbps)",
                CustomHotkeyHint = "Entrez le raccourci (ex. F7, F11, Alt+F10, Ctrl+Shift+S)",
                CustomVolumeHint = "Entrez le volume en % (ex. 50, 100, 150, 200, 300%)",

                AudioPlaySoundTitle = "Son de confirmation",
                AudioPlaySoundSub = "Bip audio confirmant la capture du clip.",
                AudioPresetTitle = "Profil d'effet sonore",
                AudioPresetSub = "Effets sonores intégrés joués lors de l'enregistrement d'un clip.",
                AudioTestBtn = "Tester le son",
                AudioCustomTitle = "Fichier audio personnalisé",
                AudioCustomSub = "Sélectionnez un fichier .wav ou .mp3 de votre choix.",
                AudioCustomBtn = "Choisir un fichier...",
                AudioSysVolTitle = "Volume du jeu et du système",
                AudioSysVolSub = "WASAPI 48kHz Loopback du périphérique par défaut.",
                AudioMicVolTitle = "Volume du microphone",
                AudioMicVolSub = "Enregistrement vocal en temps réel.",
                AudioMicDeviceTitle = "Périphérique microphone",
                AudioMicDeviceSub = "Sélectionnez le micro à capturer.",
                AudioSeparateTracksTitle = "Pistes audio séparées (Multi-piste)",
                AudioSeparateTracksSub = "Enregistrer le son du jeu et le micro sur des pistes séparées dans le fichier MP4.",

                HotkeyTitle = "Raccourci de capture",
                HotkeySub = "Raccourci global fonctionnant dans tous les jeux plein écran.",
                HotkeySecondaryTitle = "Raccourci secondaire (Clip long)",
                HotkeySecondarySub = "Raccourci supplémentaire pour enregistrer un replay plus long.",
                HotkeySecondaryKeyTitle = "Touche de raccourci secondaire",
                HotkeySecondaryKeySub = "Choisissez la touche pour les longs replays.",
                HotkeySecondaryDurationTitle = "Durée du replay secondaire",
                HotkeySecondaryDurationSub = "Durée du tampon en secondes pour le raccourci secondaire.",
                HotkeyRegisterErrorTitle = "Rewind - Raccourci",
                HotkeyRegisterErrorFormat = "Impossible d'enregistrer le raccourci {0}. Il est peut-être déjà utilisé par une autre application.",

                StorageTitle = "Gestion de l'espace disque",
                StorageSub = "Surveillance automatique de l'espace disque des clips.",
                StorageLimitToggle = "Limiter la taille du dossier de clips",
                StorageMaxSizeSub = "Taille totale maximale du dossier de clips.",
                StorageAgeTitle = "Suppression automatique des anciens clips",
                StorageAgeSub = "Supprimer les clips plus anciens qu'un nombre de jours défini.",
                StorageDisabled = "Désactivé",
                StorageDaysFormat = "{0} jours",

                ClipsTrimBtn = "Découper",
                TrimDialogTitle = "Découpage rapide de clip",
                TrimStartLabel = "Début (secondes) :",
                TrimEndLabel = "Fin (secondes) :",
                TrimSaveBtn = "Sauvegarder le clip découpé",
                TrimProcessing = "Découpage...",
                TrimCancelBtn = "Annuler",
                TrimInvalidStart = "Heure de début non valide (doit être >= 0).",
                TrimInvalidEnd = "L'heure de fin doit être supérieure à l'heure de début.",
                TrimError = "Erreur lors du découpage du clip.",
                TrimSuccess = "Clip découpé avec succès !",

                SystemLangTitle = "Langue de l'application",
                SystemLangSub = "Choisissez la langue de l'interface de Rewind.",
                SystemAutostartTitle = "Démarrer avec Windows",
                SystemAutostartSub = "Lancer Rewind automatiquement au démarrage du PC.",
                SystemStartMinTitle = "Démarrer réduit",
                SystemStartMinSub = "Lancer directement dans la barre des tâches sans ouvrir la fenêtre.",
                SystemDesktopShortcutTitle = "Raccourci sur le Bureau",
                SystemDesktopShortcutSub = "Créer ou supprimer le raccourci Rewind sur le Bureau Windows.",
                SystemStartMenuShortcutTitle = "Raccourci Menu Démarrer",
                SystemStartMenuShortcutSub = "Ajouter Rewind au Menu Démarrer et à la recherche Windows.",
                SystemHudTitle = "Notification HUD à l'écran",
                SystemHudSub = "Bannière discrète sans perte de focus lors de la sauvegarde.",
                SystemThemeTitle = "Thème visuel (Sombre / Clair)",
                SystemThemeSub = "Basculer entre le mode sombre et le mode clair.",
                ThemeDark = "Sombre",
                ThemeLight = "Clair",

                AboutVersionTitle = "Version de l'application",
                AboutVersionSub = "Fichier exécutable all-in-one sans dépendances externes.",
                AboutGpuTitle = "Encodeur matériel GPU",
                AboutGpuSub = "Encodeur détecté automatiquement : NVENC, AMD AMF, Intel QSV ou x264.",
                AboutAudioTitle = "Moteur audio",
                AboutAudioSub = "WASAPI 48kHz Stéréo avec mixeur en temps réel.",
                AboutFootprintTitle = "Consommation système",
                AboutFootprintSub = "Faible utilisation CPU et mémoire grâce à l'encodage matériel.",

                TrayHeader = "Rewind v0.2",
                TrayBufferActive = "Mémoire active",
                TrayBufferPaused = "Mémoire en pause",
                TraySaveClip = "Sauvegarder le clip",
                TrayOpenFolder = "Ouvrir le dossier",
                TrayPauseBuffer = "Mettre en pause",
                TrayResumeBuffer = "Reprendre la mémoire",
                TraySettings = "Paramètres de Rewind",
                TrayExit = "Quitter",

                HudTitleFormat = "Clip sauvegardé ({0}s)",
                HudSubtitle = "Rediffusion disponible dans le dossier.",
                HudOpenBtn = "Ouvrir le dossier",
                BalloonTitle = "Rewind actif dans la barre des tâches",
                BalloonSub = "Mémoire active. Appuyez sur {0} pour enregistrer un clip.",

                ClipsRevealBtn = "Dossier",
                ClipsDeleteConfirm = "Voulez-vous vraiment supprimer le clip {0} ?",
                ClipsDeleteTitle = "Supprimer le clip",

                SectionHeaderVideo = "Paramètres vidéo et tampon",
                SectionHeaderVideoSub = "Configurez l'écran, la durée, le débit et l'encodeur GPU.",
                SectionHeaderAudio = "Paramètres audio et mixeur",
                SectionHeaderAudioSub = "Configurez le son du jeu, l'entrée micro et les signaux sonores.",
                SectionHeaderHotkeys = "Raccourcis clavier",
                SectionHeaderHotkeysSub = "Combinaisons globales pour déclencher des replays instantanés.",
                SectionHeaderSystem = "Système, apparence et démarrage",
                SectionHeaderSystemSub = "Personnalisez le thème, l'overlay HUD et le démarrage avec Windows.",

                VideoGpuTitle = "Accélération matérielle de l'encodage",
                VideoGpuSub = "L'encodeur GPU allège la charge du processeur pendant la capture.",
                HotkeyGlobalTitle = "Mode de capture global",
                HotkeyGlobalSub = "Le raccourci est enregistré au niveau du système pour tous les jeux.",
                HotkeyBadgeText = "Fonctionne dans tous les jeux plein écran",
                SystemBufferActivityTitle = "Activité du tampon en arrière-plan",
                SystemBufferActivitySub = "Mettez en pause l'encodeur vidéo lorsque vous n'enregistrez pas.",

                AudioMicDefault = "Microphone système par défaut",
                SoundPresetDefault = "Rewind",
                SoundPresetShutter = "Obturateur",
                SoundPresetDing = "Cloche",
                SoundPresetRetro = "Rétro 8-bit",
                SoundPresetCustom = "Fichier personnalisé",
                SoundCustomEmpty = "Aucun fichier sélectionné",

                ToastClipSaved = "Clip sauvegardé avec succès !",
                ToastPlayNow = "Lire maintenant",
                TooltipLightMode = "Passer au thème clair",
                TooltipDarkMode = "Passer au thème sombre",
                TooltipMinimize = "Réduire dans la zone de notification",
                TooltipClose = "Masquer dans la zone de notification",
                FooterEscHint = "Appuyez sur [Échap] pour masquer dans la zone de notification"
            };

            // 6. Українська
            _dict["ua"] = new UiStrings {
                NavClips = "Мої повтори",
                NavVideo = "Відео та буфер",
                NavAudio = "Аудіо та мікшер",
                NavHotkeys = "Гарячі клавіші",
                NavSystem = "Налаштування",
                NavAbout = "Про програму",

                HeroHotkeyPrefix = "СКОРОЧЕННЯ: ",
                HeroTitleFormat = "Зберегти останні {0} секунд",
                HeroSubtitle = "Натисніть гарячу клавішу в будь-якій грі або на робочому столі. Запис зі звуком працює у фоні.",
                HeroButton = "Зберегти кліп зараз",

                SidebarStatusActive = "Буфер активний",
                SidebarStatusPaused = "Буфер призупинено",
                SidebarInfoFormat = "Клавіша: [{0}] • Буфер: {1}с",
                StatusActiveFormat = "Буфер активний ({0})",

                ClipsTitle = "Збережені повтори",
                ClipsOpenFolder = "Відкрити папку з кліпами",
                ClipsEmpty = "Ще немає збережених кліпів. Натисніть {0} під час гри.",
                ClipsPlay = "Відтворити",
                ClipsDelete = "Видалити",
                ClipsCopyPath = "Копіювати шлях",
                ClipsSearchPlaceholder = "Фільтр кліпів...",
                ClipsSavingStatus = "Збереження повтору ({0}с)...",
                ClipsSavingBtn = "Збереження...",

                VideoScreenTitle = "Екран для захоплення",
                VideoScreenSub = "Оберіть монітор для запису ігрових повторів.",
                ScreenLabel = "Екран",
                ScreenPrimaryBadge = "Основний",
                ScreenPrimaryDefault = "Головний системний монітор",

                VideoBufferTitle = "Активний буфер у фоні",
                VideoBufferSub = "Безперервний кільцевий буфер у фоні. Кліпи миттєво зберігаються за гарячою клавішею.",
                VideoDurationTitle = "Тривалість повтору (буфер)",
                VideoDurationSub = "Час, що записується назад при збереженні кліпу.",
                VideoFpsTitle = "Частота кадрів (FPS)",
                VideoFpsSub = "Плавність для динамічного ігрового запису.",
                VideoBitrateTitle = "Бітрейт відео",
                VideoBitrateSub = "Швидкість потоку для апаратного GPU-кодувальника.",
                VideoCursorTitle = "Записувати курсор миші",
                VideoCursorSub = "Відображати вказівник миші на записах.",
                VideoFolderTitle = "Папка для збереження кліпів",
                VideoFolderSub = "Каталог, куди зберігаються готові MP4 файли.",
                VideoFolderBtn = "Змінити папку...",
                VideoEngineTitle = "Рушій запису екрана",
                VideoEngineSub = "DirectX DDA (апаратне прискорення з авто-Гц) або GDI Grab",
                VideoEngineDda = "DirectX DDA",
                VideoEngineGdi = "GDI Grab",

                AdvancedModeTitle = "Розблокувати розширені налаштування",
                AdvancedModeSub = "Замінює кнопки та повзунки на текстові поля, де можна ввести довільні значення FPS, буфера, бітрейту та гучності.",
                CustomDurationHint = "Введіть тривалість у секундах (напр. 10, 45, 90, 180с)",
                CustomFpsHint = "Введіть довільний FPS (напр. 75, 144, 165, 240, 360)",
                CustomBitrateHint = "Введіть бітрейт у Mbps (напр. 12, 20, 35, 50 Mbps)",
                CustomHotkeyHint = "Введіть гарячу клавішу (напр. F7, F11, Alt+F10, Ctrl+Shift+S)",
                CustomVolumeHint = "Введіть гучність у % (напр. 50, 100, 150, 200, 300%)",

                AudioPlaySoundTitle = "Звук підтвердження запису",
                AudioPlaySoundSub = "Короткий звуковий сигнал підтвердження збереження.",
                AudioPresetTitle = "Вибір звукового профілю",
                AudioPresetSub = "Вбудовані звукові ефекти підтвердження збереження кліпу.",
                AudioTestBtn = "Тестувати звук",
                AudioCustomTitle = "Власний аудіофайл",
                AudioCustomSub = "Оберіть власний файл .wav або .mp3.",
                AudioCustomBtn = "Обрати файл...",
                AudioSysVolTitle = "Гучність гри та системи",
                AudioSysVolSub = "WASAPI 48kHz Loopback зі стандартного пристрою виводу.",
                AudioMicVolTitle = "Гучність мікрофона",
                AudioMicVolSub = "Запис вашого голосу в реальному часі.",
                AudioMicDeviceTitle = "Пристрій мікрофона",
                AudioMicDeviceSub = "Оберіть мікрофон для запису.",
                AudioSeparateTracksTitle = "Окремі аудіодоріжки (Multi-track)",
                AudioSeparateTracksSub = "Записувати звук гри та мікрофон на окремих доріжках у файлі MP4.",

                HotkeyTitle = "Гаряча клавіша збереження",
                HotkeySub = "Глобальна комбінація клавіш для всіх повноекранних ігор.",
                HotkeySecondaryTitle = "Друга комбінація (Довгий кліп)",
                HotkeySecondarySub = "Додаткова комбінація для запису довшого повтору (наприклад, усього раунду).",
                HotkeySecondaryKeyTitle = "Клавіша другого скорочення",
                HotkeySecondaryKeySub = "Оберіть комбінацію клавіш для тривалого повтору.",
                HotkeySecondaryDurationTitle = "Тривалість другого повтору",
                HotkeySecondaryDurationSub = "Час буфера в секундах для другого скорочення.",
                HotkeyRegisterErrorTitle = "Rewind - Гаряча клавіша",
                HotkeyRegisterErrorFormat = "Не вдалося зареєструвати клавішу {0}. Можливо, вона вже використовується іншою програмою.",

                StorageTitle = "Керування пам'яттю диска",
                StorageSub = "Автоматичний контроль вільного простору на диску з кліпами.",
                StorageLimitToggle = "Обмежити розмір папки кліпів",
                StorageMaxSizeSub = "Максимальний загальний розмір папки з кліпами.",
                StorageAgeTitle = "Автоматичне видалення старих кліпів",
                StorageAgeSub = "Видаляти кліпи старіші за вказану кількість днів.",
                StorageDisabled = "Вимкнено",
                StorageDaysFormat = "{0} дн.",

                ClipsTrimBtn = "Обрізати",
                TrimDialogTitle = "Швидке обрізання кліпу",
                TrimStartLabel = "Початок (секунди):",
                TrimEndLabel = "Кінець (секунди):",
                TrimSaveBtn = "Зберегти обрізаний кліп",
                TrimProcessing = "Обрізання...",
                TrimCancelBtn = "Скасувати",
                TrimInvalidStart = "Неприпустимий час початку (має бути >= 0).",
                TrimInvalidEnd = "Час завершення має бути більшим за час початку.",
                TrimError = "Помилка під час обрізання кліпу.",
                TrimSuccess = "Кліп успішно обрізано!",

                SystemLangTitle = "Мова програми",
                SystemLangSub = "Оберіть мову інтерфейсу Rewind.",
                SystemAutostartTitle = "Запускати разом з Windows",
                SystemAutostartSub = "Автоматичний запуск програми при старті ПК.",
                SystemStartMinTitle = "Запускати згорнутим",
                SystemStartMinSub = "Старт програми у треї без відкриття головного вікна.",
                SystemDesktopShortcutTitle = "Ярлик на Робочому столі",
                SystemDesktopShortcutSub = "Створити або видалити ярлик Rewind на Робочому столі Windows.",
                SystemStartMenuShortcutTitle = "Ярлик у Меню Пуск",
                SystemStartMenuShortcutSub = "Додати Rewind до Меню Пуск та пошуку Windows.",
                SystemHudTitle = "HUD-сповіщення після запису",
                SystemHudSub = "Непомітний банер на екрані без втрати фокусу в іграх.",
                SystemThemeTitle = "Тема інтерфейсу (Темна / Світла)",
                SystemThemeSub = "Перемикання між темним та світлим оформленням.",
                ThemeDark = "Темна",
                ThemeLight = "Світла",

                AboutVersionTitle = "Версія програми",
                AboutVersionSub = "Автономний single-file виконуваний файл без сторонніх бібліотек.",
                AboutGpuTitle = "Апаратний GPU-кодувальник",
                AboutGpuSub = "Автовизначення кодувальника: NVENC, AMD AMF, Intel QSV або x264.",
                AboutAudioTitle = "Звуковий рушій",
                AboutAudioSub = "WASAPI 48kHz Стерео з мікшером у реальному часі.",
                AboutFootprintTitle = "Навантаження на систему",
                AboutFootprintSub = "Низьке навантаження на процесор і пам'ять завдяки апаратному кодуванню.",

                TrayHeader = "Rewind v0.2",
                TrayBufferActive = "Буфер активний",
                TrayBufferPaused = "Буфер призупинено",
                TraySaveClip = "Зберегти повтор",
                TrayOpenFolder = "Відкрити папку з кліпами",
                TrayPauseBuffer = "Призупинити буфер",
                TrayResumeBuffer = "Відновити буфер",
                TraySettings = "Налаштування Rewind",
                TrayExit = "Вийти з програми",

                HudTitleFormat = "Кліп збережено ({0}с)",
                HudSubtitle = "Повтор готовий у папці з кліпами.",
                HudOpenBtn = "Відкрити папку",
                BalloonTitle = "Rewind активний у системному треї",
                BalloonSub = "Буфер працює у фоні. Натисніть {0}, щоб зберегти кліп.",

                ClipsRevealBtn = "Папка",
                ClipsDeleteConfirm = "Ви дійсно бажаєте видалити кліп {0}?",
                ClipsDeleteTitle = "Видалити кліп",

                SectionHeaderVideo = "Відео та параметри буфера",
                SectionHeaderVideoSub = "Налаштуйте екран, тривалість, частоту кадрів та GPU-кодер.",
                SectionHeaderAudio = "Аудіо та мікшер",
                SectionHeaderAudioSub = "Налаштування звуку гри, мікрофона та звукового підтвердження.",
                SectionHeaderHotkeys = "Гарячі клавіші",
                SectionHeaderHotkeysSub = "Глобальні клавіші для миттєвого збереження повторів.",
                SectionHeaderSystem = "Система, вигляд та автозапуск",
                SectionHeaderSystemSub = "Персоналізація теми, HUD-сповіщень та автозапуску з Windows.",

                VideoGpuTitle = "Апаратне прискорення кодування",
                VideoGpuSub = "Апаратний GPU-кодувальник розвантажує процесор під час запису гри.",
                HotkeyGlobalTitle = "Режим глобального перехоплення",
                HotkeyGlobalSub = "Комбінація реєструється в системі для всіх повноекранних ігор.",
                HotkeyBadgeText = "Працює у будь-якій повноекранній грі",
                SystemBufferActivityTitle = "Активність фонового буфера",
                SystemBufferActivitySub = "Ви можете тимчасово зупинити відеокодер, коли не плануєте записувати повтори.",

                AudioMicDefault = "Головний системний мікрофон",
                SoundPresetDefault = "Rewind",
                SoundPresetShutter = "Затвор",
                SoundPresetDing = "Дзвіночок",
                SoundPresetRetro = "Ретро 8-біт",
                SoundPresetCustom = "Власний файл",
                SoundCustomEmpty = "Файл не обрано",

                ToastClipSaved = "Кліп успішно збережено!",
                ToastPlayNow = "Відтворити зараз",
                TooltipLightMode = "Перемкнути на світлу тему",
                TooltipDarkMode = "Перемкнути на темну тему",
                TooltipMinimize = "Згорнути в трей",
                TooltipClose = "Сховати в трей",
                FooterEscHint = "Натисніть [Esc], щоб сховати в трей"
            };
        }

        public static UiStrings Get(string langCode) {
            if (string.IsNullOrEmpty(langCode)) langCode = "pl";
            UiStrings s;
            if (_dict.TryGetValue(langCode, out s)) {
                return s;
            }
            return _dict["pl"];
        }

        public static Dictionary<string, string> AvailableLanguages {
            get {
                return new Dictionary<string, string> {
                    { "pl", "PL \u00b7 Polski" },
                    { "en", "EN \u00b7 English" },
                    { "de", "DE \u00b7 Deutsch" },
                    { "es", "ES \u00b7 Espa\u00f1ol" },
                    { "fr", "FR \u00b7 Fran\u00e7ais" },
                    { "ua", "UA \u00b7 \u0423\u043a\u0440\u0430\u0457\u043d\u0441\u044c\u043a\u0430" }
                };
            }
        }
    }
}
