(() => {
  'use strict';

  // Exact monochrome 24x24 SVG paths from E:\clipowanie\src\Icons.cs
  const ICONS = {
    BrandRewind: 'M 3 12 A 9 9 0 1 0 5.6 5.6 L 3 8 M 3 3 L 3 8 L 8 8 M 10 9 L 16 12 L 10 15 Z',
    RecordRing: 'M 12 3 A 9 9 0 1 0 12 21 A 9 9 0 1 0 12 3 Z',
    RecordDot: 'M 12 8 A 4 4 0 1 0 12 16 A 4 4 0 1 0 12 8 Z',
    Clips: 'M 4 5 L 20 5 A 2 2 0 0 1 22 7 L 22 17 A 2 2 0 0 1 20 19 L 4 19 A 2 2 0 0 1 2 17 L 2 7 A 2 2 0 0 1 4 5 Z M 7 5 L 7 19 M 17 5 L 17 19 M 2 9.5 L 7 9.5 M 2 14.5 L 7 14.5 M 17 9.5 L 22 9.5 M 17 14.5 L 22 14.5',
    Video: 'M 3 6 L 14 6 A 2 2 0 0 1 16 8 L 16 16 A 2 2 0 0 1 14 18 L 3 18 A 2 2 0 0 1 1 16 L 1 8 A 2 2 0 0 1 3 6 Z M 16 10.5 L 22.5 7 L 22.5 17 L 16 13.5 Z',
    Audio: 'M 11 5 L 6 9 L 2 9 L 2 15 L 6 15 L 11 19 Z M 15.5 8.5 A 5 5 0 0 1 15.5 15.5 M 19 5 A 10 10 0 0 1 19 19',
    Hotkeys: 'M 3 6 L 21 6 A 2 2 0 0 1 23 8 L 23 16 A 2 2 0 0 1 21 18 L 3 18 A 2 2 0 0 1 1 16 L 1 8 A 2 2 0 0 1 3 6 Z M 6 10 L 7 10 M 10 10 L 11 10 M 14 10 L 15 10 M 18 10 L 19 10 M 7 14 L 17 14',
    Sliders: 'M 4 21 L 4 14 M 4 10 L 4 3 M 12 21 L 12 12 M 12 8 L 12 3 M 20 21 L 20 16 M 20 12 L 20 3 M 1 14 L 7 14 M 9 8 L 15 8 M 17 16 L 23 16',
    Play: 'M 7 5 L 19 12 L 7 19 Z',
    Pause: 'M 7 5 L 10.5 5 L 10.5 19 L 7 19 Z M 13.5 5 L 17 5 L 17 19 L 13.5 19 Z',
    Folder: 'M 3 6 A 2 2 0 0 1 5 4 L 9 4 L 11 6 L 19 6 A 2 2 0 0 1 21 8 L 21 17 A 2 2 0 0 1 19 19 L 5 19 A 2 2 0 0 1 3 17 Z',
    Scissors: 'M 6 9 A 3 3 0 1 0 6 3 A 3 3 0 1 0 6 9 Z M 6 21 A 3 3 0 1 0 6 15 A 3 3 0 1 0 6 21 Z M 20 4 L 8.1 15.9 M 14.5 14.5 L 20 20 M 8.1 8.1 L 12 12',
    Trash: 'M 3 6 L 21 6 M 8 6 L 8 4 A 2 2 0 0 1 10 2 L 14 2 A 2 2 0 0 1 16 4 L 16 6 M 19 6 L 18 20 A 2 2 0 0 1 16 22 L 8 22 A 2 2 0 0 1 6 20 L 5 6 M 10 11 L 10 17 M 14 11 L 14 17',
    Search: 'M 11 3 A 8 8 0 1 0 11 19 A 8 8 0 1 0 11 3 Z M 21 21 L 16.65 16.65',
    ChevronDown: 'M 6 9 L 12 15 L 18 9',
    Check: 'M 5 13 L 9 17 L 19 7',
    Close: 'M 6 6 L 18 18 M 18 6 L 6 18',
    Minimize: 'M 5 12 L 19 12',
    Sun: 'M 12 7 A 5 5 0 1 0 12 17 A 5 5 0 1 0 12 7 Z M 12 2 L 12 4 M 12 20 L 12 22 M 4.9 4.9 L 6.3 6.3 M 17.7 17.7 L 19.1 19.1 M 2 12 L 4 12 M 20 12 L 22 12 M 6.3 17.7 L 4.9 19.1 M 19.1 4.9 L 17.7 6.3',
    Moon: 'M 21 12.8 A 9 9 0 1 1 11.2 3 A 7 7 0 0 0 21 12.8 Z',
    Cpu: 'M 6 6 L 18 6 L 18 18 L 6 18 Z M 9 2 L 9 6 M 15 2 L 15 6 M 9 18 L 9 22 M 15 18 L 15 22 M 2 9 L 6 9 M 2 15 L 6 15 M 18 9 L 22 9 M 18 15 L 22 15 M 10 10 L 14 10 L 14 14 L 10 14 Z',
    Globe: 'M 12 2 A 10 10 0 1 0 12 22 A 10 10 0 1 0 12 2 Z M 2 12 L 22 12 M 12 2 A 15 15 0 0 1 16 12 A 15 15 0 0 1 12 22 A 15 15 0 0 1 8 12 A 15 15 0 0 1 12 2 Z',
  };

  const LANGUAGES = [
    { code: 'pl', label: 'PL \u00b7 Polski' },
    { code: 'en', label: 'EN \u00b7 English' },
    { code: 'de', label: 'DE \u00b7 Deutsch' },
    { code: 'es', label: 'ES \u00b7 Espa\u00f1ol' },
    { code: 'fr', label: 'FR \u00b7 Fran\u00e7ais' },
    { code: 'ua', label: 'UA \u00b7 \u0423\u043a\u0440\u0430\u0457\u043d\u0441\u044c\u043a\u0430' },
  ];

  const DEFAULT_STRINGS = {
    NavClips: 'Moje powtórki',
    NavVideo: 'Wideo i bufor',
    NavAudio: 'Dźwięk i mikser',
    NavHotkeys: 'Skróty klawiszowe',
    NavSystem: 'Ustawienia',
    HeroButton: 'Zapisz klip teraz',
    SidebarStatusActive: 'Bufor aktywny',
    SidebarStatusPaused: 'Bufor wstrzymany',
    ClipsTitle: 'Zapisane powtórki',
    ClipsOpenFolder: 'Otwórz folder z klipami',
    ClipsEmpty: 'Brak nagranych klipów. Wciśnij {0} podczas gry, aby zapisać powtórkę.',
    ClipsPlay: 'Odtwórz',
    ClipsDelete: 'Usuń',
    ClipsSearchPlaceholder: 'Szukaj klipów...',
    ClipsSavingStatus: 'Zapisywanie powtórki ({0}s)...',
    ClipsSavingBtn: 'Zapisywanie...',
    ClipsRevealBtn: 'Folder',
    ClipsTrimBtn: 'Wytnij',
    ClipsDeleteConfirm: 'Czy na pewno usunąć klip {0}?',
    ClipsDeleteTitle: 'Usuń klip',
    VideoScreenTitle: 'Monitor do przechwytywania',
    VideoScreenSub: 'Wybierz ekran, z którego rejestrowane są powtórki.',
    ScreenLabel: 'Ekran',
    ScreenPrimaryBadge: 'Główny',
    ScreenPrimaryDefault: 'Główny monitor systemowy',
    VideoDurationTitle: 'Długość powtórki (bufor)',
    VideoDurationSub: 'Czas rejestrowany wstecz przy zapisie powtórki.',
    VideoFpsTitle: 'Płynność nagrania (FPS)',
    VideoFpsSub: 'Docelowa liczba klatek na sekundę.',
    VideoBitrateTitle: 'Jakość / Bitrate',
    VideoBitrateSub: 'Wyższy bitrate zapewnia ostrzejszy obraz.',
    VideoCursorTitle: 'Przechwytywanie kursora',
    VideoCursorSub: 'Pokazuj kursor myszy na nagraniach.',
    VideoFolderTitle: 'Folder zapisu klipów',
    VideoFolderSub: 'Miejsce zapisu powtórek MP4.',
    VideoFolderBtn: 'Zmień folder',
    VideoEngineTitle: 'Silnik przechwytywania',
    VideoEngineSub: 'DirectX DDA jest najszybszy w grach, GDI działa awaryjnie.',
    VideoEngineDda: 'DirectX DDA',
    VideoEngineGdi: 'GDI',
    VideoGpuTitle: 'Sprzętowa akceleracja kodowania',
    VideoGpuSub: 'Koder GPU odciąża procesor podczas grania.',
    AdvancedModeTitle: 'Tryb zaawansowany',
    AdvancedModeSub: 'Odblokuj własne wartości numeryczne i skróty.',
    CustomDurationHint: 'Wpisz czas w sekundach (5-600)',
    CustomFpsHint: 'Wpisz FPS (15-360)',
    CustomBitrateHint: 'Wpisz bitrate w Mbps (2-150)',
    CustomHotkeyHint: 'Np. F8, Alt+C, Ctrl+Shift+R',
    CustomVolumeHint: 'Wpisz głośność % (0-1000)',
    AudioPlaySoundTitle: 'Potwierdzenie dźwiękowe',
    AudioPlaySoundSub: 'Odtwarzaj krótki dźwięk po zapisaniu klipu.',
    AudioPresetTitle: 'Profil dźwięku',
    AudioPresetSub: 'Wybierz sygnał zapisu powtórki.',
    AudioCustomTitle: 'Własny plik audio',
    AudioCustomSub: 'Wybierz plik WAV lub MP3.',
    AudioCustomBtn: 'Wybierz plik',
    AudioSysVolTitle: 'Głośność gry / systemu',
    AudioSysVolSub: 'Poziom dźwięku aplikacji i gier.',
    AudioMicVolTitle: 'Głośność mikrofonu',
    AudioMicVolSub: 'Poziom wzmocnienia Twojego głosu.',
    AudioMicDeviceTitle: 'Urządzenie mikrofonu',
    AudioMicDeviceSub: 'Wybierz źródło wejścia głosowego.',
    AudioSeparateTracksTitle: 'Osobne ścieżki audio',
    AudioSeparateTracksSub: 'Zapisz grę i mikrofon na osobnych ścieżkach w MP4.',
    AudioMicDefault: 'Domyślny mikrofon systemowy',
    SoundPresetDefault: 'Rewind',
    SoundPresetShutter: 'Migawka',
    SoundPresetDing: 'Dzwonek',
    SoundPresetRetro: 'Retro 8-bit',
    SoundPresetCustom: 'Własny plik',
    SoundCustomEmpty: 'Nie wybrano pliku',
    HotkeyTitle: 'Główny skrót powtórki',
    HotkeySub: 'Globalny klawisz zapisu klipu.',
    HotkeyGlobalTitle: 'Tryb globalnego przechwytywania',
    HotkeyGlobalSub: 'Skrót działa w aplikacjach pełnoekranowych.',
    HotkeyBadgeText: 'Działa w każdej grze pełnoekranowej',
    HotkeySecondaryTitle: 'Dodatkowy długi klip',
    HotkeySecondarySub: 'Drugi skrót zapisujący dłuższą powtórkę.',
    HotkeySecondaryKeyTitle: 'Skrót długiego klipu',
    HotkeySecondaryKeySub: 'Klawisz wyzwalający dłuższy zapis.',
    HotkeySecondaryDurationTitle: 'Czas długiego klipu',
    HotkeySecondaryDurationSub: 'Długość powtórki dla drugiego skrótu.',
    StorageTitle: 'Maksymalny rozmiar folderu',
    StorageSub: 'Automatycznie usuwaj najstarsze klipy po przekroczeniu limitu.',
    StorageLimitToggle: 'Limit miejsca na dysku',
    StorageMaxSizeSub: 'Maksymalna łączna pojemność folderu z klipami.',
    StorageAgeTitle: 'Automatyczne czyszczenie',
    StorageAgeSub: 'Usuwaj klipy starsze niż wybrana liczba dni.',
    StorageDisabled: 'Wyłączone',
    StorageDaysFormat: '{0} dni',
    TrimDialogTitle: 'Przytnij klip',
    TrimStartLabel: 'Początek (sek.)',
    TrimEndLabel: 'Koniec (sek.)',
    TrimSaveBtn: 'Zapisz przyciętą kopię',
    TrimProcessing: 'Przycinanie...',
    TrimCancelBtn: 'Anuluj',
    TrimInvalidStart: 'Nieprawidłowy czas początkowy.',
    TrimInvalidEnd: 'Czas końcowy musi być większy od początkowego.',
    TrimError: 'Nie udało się przyciąć klipu.',
    TrimSuccess: 'Przycięto pomyślnie:',
    SystemLangTitle: 'Język interfejsu',
    SystemLangSub: 'Wybierz język aplikacji.',
    SystemAutostartTitle: 'Uruchamiaj z Windows',
    SystemAutostartSub: 'Automatyczny start bufora po zalogowaniu.',
    SystemStartMinTitle: 'Startuj zminimalizowany',
    SystemStartMinSub: 'Uruchamiaj cicho w zasobniku systemowym.',
    SystemDesktopShortcutTitle: 'Skrót na pulpicie',
    SystemDesktopShortcutSub: 'Utwórz lub usuń ikonę na pulpicie.',
    SystemStartMenuShortcutTitle: 'Skrót w Menu Start',
    SystemStartMenuShortcutSub: 'Dodaj Rewind do listy aplikacji Windows.',
    SystemHudTitle: 'Powiadomienia HUD',
    SystemHudSub: 'Pokaż dyskretny baner po zapisaniu powtórki.',
    SystemThemeTitle: 'Motyw interfejsu',
    SystemThemeSub: 'Ciemny lub jasny wygląd aplikacji.',
    ThemeDark: 'Ciemny',
    ThemeLight: 'Jasny',
    SystemBufferActivityTitle: 'Aktywność bufora w tle',
    SystemBufferActivitySub: 'Możesz tymczasowo wstrzymać przechwytywanie.',
    TrayPauseBuffer: 'Wstrzymaj bufor',
    TrayResumeBuffer: 'Wznów bufor',
    AboutVersionTitle: 'Wersja aplikacji',
    AboutVersionSub: 'Wydanie Rewind dla Windows.',
    AboutGpuTitle: 'Koder sprzętowy',
    AboutGpuSub: 'Aktywny silnik kompresji wideo.',
    AboutAudioTitle: 'System audio',
    AboutAudioSub: 'Przechwytywanie dźwięku w czasie rzeczywistym.',
    SectionHeaderVideo: 'Wideo i parametry bufora',
    SectionHeaderVideoSub: 'Skonfiguruj ekran, długość powtórki, FPS i jakość obrazu.',
    SectionHeaderAudio: 'Dźwięk i mikser',
    SectionHeaderAudioSub: 'Zarządzaj głośnością gry, mikrofonem i powiadomieniami.',
    SectionHeaderHotkeys: 'Skróty klawiszowe',
    SectionHeaderHotkeysSub: 'Globalne skróty zapisu krótkich i długich klipów.',
    SectionHeaderSystem: 'System, wygląd i autostart',
    SectionHeaderSystemSub: 'Personalizacja motywu, limitów dysku i integracji z Windows.',
    ToastClipSaved: 'Klip zapisany!',
    ToastPlayNow: 'Odtwórz teraz',
    TooltipLightMode: 'Przełącz na motyw jasny',
    TooltipDarkMode: 'Przełącz na motyw ciemny',
    TooltipMinimize: 'Minimalizuj do zasobnika',
    TooltipClose: 'Schowaj do zasobnika',
    FooterEscHint: 'Naciśnij [Esc], aby schować do zasobnika',
  };

  const state = {
    activeTab: 0,
    snapshot: null,
    selectedClipPath: null,
    isSavingClip: false,
    toastMode: 'none', // 'none' | 'saving' | 'saved' | 'trimmed'
    toastFileName: '',
    toastDuration: 0,
    toastClipPath: '',
    lastSavedClipPath: '',
    trimTargetPath: null,
    trimBusy: false,
    deleteTargetPath: null,
    openDropdown: null,
    renderedSettingsKey: '',
    forceSettingsSync: false,
    introPlayed: false,
  };

  function playIntroAnimationOnce() {
    if (state.introPlayed) return;
    state.introPlayed = true;
    const shell = document.getElementById('app-shell');
    if (!shell) return;
    shell.classList.remove('intro-animate');
    void shell.offsetWidth;
    shell.classList.add('intro-animate');
    const cleanup = () => shell.classList.remove('intro-animate');
    shell.addEventListener('animationend', cleanup, { once: true });
    setTimeout(cleanup, 550);
  }

  function post(cmd, payload = {}) {
    if (window.ipc && typeof window.ipc.postMessage === 'function') {
      window.ipc.postMessage(JSON.stringify({ cmd, ...payload }));
    }
  }

  function cleanText(text) {
    if (!text) return '';
    let out = '';
    for (let i = 0; i < text.length; i++) {
      const code = text.charCodeAt(i);
      if (code >= 0xD800 && code <= 0xDFFF) continue;
      if (code === 0xFE0F || code === 0x200D || code === 0x20E3) continue;
      if ((code >= 0x2100 && code <= 0x27BF) || (code >= 0x25A0 && code <= 0x25FF)) continue;
      out += text[i];
    }
    return out.trim().replace(/  +/g, ' ');
  }

  function cleanStatusText(text) {
    return cleanText(text).replace('(NVENC)', '').trim();
  }

  function t(key) {
    const strings = (state.snapshot && state.snapshot.strings) || {};
    const camel = key.charAt(0).toLowerCase() + key.slice(1);
    const raw = strings[key] ?? strings[camel] ?? DEFAULT_STRINGS[key] ?? '';
    return cleanText(String(raw));
  }

  function fmt(template, ...args) {
    let out = String(template || '');
    args.forEach((arg, idx) => {
      out = out.replace(new RegExp(`\\{${idx}\\}`, 'g'), String(arg ?? ''));
    });
    return out;
  }

  function lText(pl, en, de, es, fr, ua) {
    const lang = (state.snapshot?.settings?.Language || 'pl').toLowerCase();
    if (lang === 'en') return en;
    if (lang === 'de') return de;
    if (lang === 'es') return es;
    if (lang === 'fr') return fr;
    if (lang === 'ua') return ua;
    return pl;
  }

  function svgIcon(name, size = 15, strokeWidth = 1.75, filled = false) {
    const d = ICONS[name] || '';
    const ns = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('width', String(size));
    svg.setAttribute('height', String(size));
    svg.setAttribute('aria-hidden', 'true');
    const path = document.createElementNS(ns, 'path');
    path.setAttribute('d', d);
    if (filled) {
      path.setAttribute('fill', 'currentColor');
    } else {
      path.setAttribute('fill', 'none');
      path.setAttribute('stroke', 'currentColor');
      path.setAttribute('stroke-width', String(strokeWidth));
      path.setAttribute('stroke-linecap', 'round');
      path.setAttribute('stroke-linejoin', 'round');
    }
    svg.appendChild(path);
    return svg;
  }

  function svgRecordGlyph(size = 12) {
    const ns = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('width', String(size));
    svg.setAttribute('height', String(size));
    svg.setAttribute('aria-hidden', 'true');

    const ring = document.createElementNS(ns, 'path');
    ring.setAttribute('d', ICONS.RecordRing);
    ring.setAttribute('fill', 'none');
    ring.setAttribute('stroke', 'currentColor');
    ring.setAttribute('stroke-width', '2.0');

    const dot = document.createElementNS(ns, 'path');
    dot.setAttribute('d', ICONS.RecordDot);
    dot.setAttribute('fill', 'currentColor');

    svg.appendChild(ring);
    svg.appendChild(dot);
    return svg;
  }

  function setIcon(el, name, size = 15, strokeWidth = 1.75, filled = false) {
    if (!el) return;
    el.innerHTML = '';
    el.appendChild(svgIcon(name, size, strokeWidth, filled));
  }

  function el(tag, className, text) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined && text !== null) node.textContent = text;
    return node;
  }

  function getEncoderShort() {
    const eng = state.snapshot?.engine;
    if (eng?.activeEncoderShort) return eng.activeEncoderShort;
    const disp = eng?.activeEncoderDisplay || '';
    if (/nvenc/i.test(disp)) return 'NVENC';
    if (/amf/i.test(disp)) return 'AMF';
    if (/qsv/i.test(disp)) return 'QSV';
    if (/x264/i.test(disp)) return 'x264';
    const enc = eng?.activeEncoder || 'h264_nvenc';
    if (enc === 'h264_nvenc') return 'NVENC';
    if (enc === 'h264_amf') return 'AMF';
    if (enc === 'h264_qsv') return 'QSV';
    if (enc === 'libx264') return 'x264';
    return enc.replace('h264_', '').toUpperCase();
  }

  function getEncoderDisplay() {
    const eng = state.snapshot?.engine;
    if (eng?.activeEncoderDisplay) return eng.activeEncoderDisplay;
    const enc = eng?.activeEncoder || 'h264_nvenc';
    if (enc === 'h264_nvenc') return 'NVIDIA NVENC';
    if (enc === 'h264_amf') return 'AMD AMF';
    if (enc === 'h264_qsv') return 'Intel QSV';
    if (enc === 'libx264') return 'CPU x264';
    return enc;
  }

  function getAudioSampleRateLabel() {
    const hz = state.snapshot?.engine?.activeAudioSampleRate || 48000;
    const khz = (hz / 1000).toFixed(1).replace(/\.0$/, '');
    return `${khz}kHz`;
  }

  function getCaptureModeLabel() {
    const eng = state.snapshot?.engine;
    if (eng?.activeCaptureMode) return eng.activeCaptureMode;
    return state.snapshot?.settings?.CaptureEngine === 'GDI' ? t('VideoEngineGdi') : t('VideoEngineDda');
  }

  function initStaticIcons() {
    setIcon(document.getElementById('brand-logo-fallback'), 'BrandRewind', 14, 2.0);
    setIcon(document.getElementById('btn-minimize'), 'Minimize', 11, 1.75);
    setIcon(document.getElementById('btn-close'), 'Close', 11, 1.75);
    document.querySelectorAll('.nav-icon[data-icon]').forEach((node) => {
      setIcon(node, node.getAttribute('data-icon'), 14.5, 1.8);
    });
    const saveIconHost = document.getElementById('save-replay-icon');
    saveIconHost.innerHTML = '';
    saveIconHost.appendChild(svgRecordGlyph(12));
    setIcon(document.getElementById('search-icon-host'), 'Search', 13, 1.8);
    setIcon(document.getElementById('clips-search-clear'), 'Close', 10, 1.8);
    setIcon(document.getElementById('inspector-thumb-fallback'), 'Video', 22, 1.6);
    setIcon(document.getElementById('inspector-play-badge'), 'Play', 13, 1.6, true);
    setIcon(document.getElementById('footer-cpu-icon'), 'Cpu', 11, 1.8);
    setIcon(document.getElementById('trim-modal-icon'), 'Scissors', 15, 1.8);
    setIcon(document.getElementById('trim-close-btn'), 'Close', 11, 1.8);
    setIcon(document.getElementById('delete-modal-icon'), 'Trash', 15, 1.8);
    setIcon(document.getElementById('delete-close-btn'), 'Close', 11, 1.8);
  }

  function applyThemeVisuals() {
    const isDark = (state.snapshot?.settings?.Theme || 'Dark') !== 'Light';
    document.documentElement.setAttribute('data-theme', isDark ? 'dark' : 'light');
    const themeBtn = document.getElementById('btn-theme');
    setIcon(themeBtn, isDark ? 'Sun' : 'Moon', 13.5, 1.75);
    themeBtn.title = isDark ? t('TooltipLightMode') : t('TooltipDarkMode');
    document.getElementById('btn-minimize').title = t('TooltipMinimize');
    document.getElementById('btn-close').title = t('TooltipClose');
  }

  function updateShellChrome() {
    if (!state.snapshot) return;
    const { settings, engine } = state.snapshot;
    const isRec = !!engine.isRecording;

    document.getElementById('nav-label-0').textContent = t('NavClips');
    document.getElementById('nav-label-1').textContent = t('NavVideo');
    document.getElementById('nav-label-2').textContent = t('NavAudio');
    document.getElementById('nav-label-3').textContent = t('NavHotkeys');
    document.getElementById('nav-label-4').textContent = t('NavSystem');

    const statusPill = document.getElementById('header-status-pill');
    statusPill.classList.toggle('live', isRec);
    statusPill.classList.toggle('paused', !isRec);
    statusPill.title = isRec ? t('TrayPauseBuffer') : t('TrayResumeBuffer');
    document.getElementById('header-status-text').textContent = isRec ? 'REC' : 'PAUSED';
    document.getElementById('header-encoder-pill').textContent = getEncoderShort();

    const saveBtn = document.getElementById('btn-save-replay');
    saveBtn.disabled = state.isSavingClip;
    document.getElementById('save-replay-label').textContent = state.isSavingClip
      ? t('ClipsSavingBtn')
      : `${t('HeroButton')} (${settings.Hotkey})`;

    const longBtn = document.getElementById('btn-save-long');
    if (settings.SecondaryHotkeyEnabled) {
      longBtn.style.display = 'flex';
      document.getElementById('save-long-label').textContent = `${settings.SecondaryHotkey}  \u2022  ${settings.SecondaryClipDuration}s`;
    } else {
      longBtn.style.display = 'none';
    }

    setIcon(document.getElementById('dock-toggle-icon'), isRec ? 'Pause' : 'Play', 10.5, 1.5, true);
    document.getElementById('dock-toggle-label').textContent = isRec ? t('TrayPauseBuffer') : t('TrayResumeBuffer');

    document.getElementById('footer-engine-text').textContent =
      `${getEncoderDisplay()}  \u2022  ${getCaptureModeLabel()}  \u2022  WASAPI ${getAudioSampleRateLabel()}`;
    document.getElementById('footer-esc-hint').textContent = t('FooterEscHint');

    // Toolbar + Inspector telemetry
    document.getElementById('clips-search-input').placeholder = t('ClipsSearchPlaceholder');
    const toolbarOpenBtn = document.getElementById('btn-toolbar-open-folder');
    toolbarOpenBtn.innerHTML = '';
    const iconSpan = el('span', 'btn-icon');
    setIcon(iconSpan, 'Folder', 12.5, 1.75);
    toolbarOpenBtn.appendChild(iconSpan);
    toolbarOpenBtn.appendChild(document.createTextNode(t('ClipsOpenFolder')));

    document.getElementById('inspector-kicker').textContent =
      lText('PODGL\u0104D KLIPU', 'CLIP PREVIEW', 'CLIP-VORSCHAU', 'VISTA PREVIA', 'APER\u00c7U DU CLIP', '\u041f\u0415\u0420\u0415\u0413\u041b\u042f\u0414 \u041a\u041b\u0406\u041f\u0423');
    document.getElementById('tile-lbl-dur').textContent =
      lText('Bufor', 'Buffer', 'Puffer', 'B\u00fafer', 'Tampon', '\u0411\u0443\u0444\u0435\u0440');
    document.getElementById('tile-lbl-engine').textContent =
      lText('Silnik', 'Engine', 'Engine', 'Motor', 'Moteur', '\u0420\u0443\u0448\u0456\u0439');

    document.getElementById('deck-status-sub').textContent = isRec
      ? cleanStatusText(t('SidebarStatusActive'))
      : cleanStatusText(t('SidebarStatusPaused'));
    const deckPill = document.getElementById('deck-status-pill');
    deckPill.classList.toggle('live', isRec);
    deckPill.classList.toggle('paused', !isRec);
    document.getElementById('deck-status-text').textContent = isRec ? 'LIVE' : 'PAUSED';

    document.getElementById('stat-dur-val').textContent = `${settings.ClipDuration}s`;
    document.getElementById('stat-fps-val').textContent = String(settings.Fps);
    document.getElementById('stat-bit-val').textContent = String(settings.Bitrate || '12M').replace('M', ' Mbps');
    document.getElementById('stat-engine-val').textContent = getCaptureModeLabel();

    const inspOpenBtn = document.getElementById('insp-open-folder-btn');
    inspOpenBtn.innerHTML = '';
    const inspFldIcon = el('span', 'btn-icon');
    setIcon(inspFldIcon, 'Folder', 13, 1.75);
    inspOpenBtn.appendChild(inspFldIcon);
    inspOpenBtn.appendChild(document.createTextNode(t('ClipsOpenFolder')));

    renderToastBanner();
  }

  function renderToastBanner() {
    const banner = document.getElementById('toast-banner');
    const iconHost = document.getElementById('toast-icon-host');
    const textEl = document.getElementById('toast-text');
    const openBtn = document.getElementById('toast-open-btn');

    if (state.toastMode === 'none') {
      banner.style.display = 'none';
      return;
    }

    banner.style.display = 'flex';
    if (state.toastMode === 'saving') {
      banner.classList.add('saving');
      iconHost.innerHTML = '';
      iconHost.appendChild(svgRecordGlyph(13));
      textEl.textContent = fmt(t('ClipsSavingStatus'), state.toastDuration);
      openBtn.style.display = 'none';
    } else if (state.toastMode === 'saved') {
      banner.classList.remove('saving');
      setIcon(iconHost, 'Check', 14, 2.0);
      textEl.textContent = `${t('ClipsTitle')}: ${state.toastFileName} (${state.toastDuration}s)`;
      openBtn.textContent = t('ToastPlayNow');
      openBtn.style.display = 'inline-block';
    } else if (state.toastMode === 'trimmed') {
      banner.classList.remove('saving');
      setIcon(iconHost, 'Scissors', 13, 1.9);
      textEl.textContent = `${t('TrimSuccess')} ${state.toastFileName}`;
      openBtn.textContent = t('ToastPlayNow');
      openBtn.style.display = 'inline-block';
    }
  }

  function renderClipsList() {
    if (!state.snapshot) return;
    const { clips, totalClips, totalMb, searchQuery, settings } = state.snapshot;
    const query = (searchQuery || '').trim();
    const sizeStr = totalMb >= 1024 ? `${(totalMb / 1024).toFixed(2)} GB` : `${totalMb.toFixed(1)} MB`;
    document.getElementById('clips-stats-text').textContent = query
      ? `${clips.length} / ${totalClips}  \u2022  ${sizeStr}`
      : `${totalClips}  \u2022  ${sizeStr}`;

    const listEl = document.getElementById('clips-list');
    const emptyEl = document.getElementById('clips-empty');
    listEl.innerHTML = '';

    if (!clips || clips.length === 0) {
      emptyEl.style.display = 'block';
      emptyEl.textContent = query
        ? lText('Brak pasuj\u0105cych klip\u00f3w.', 'No matching clips.', 'Keine passenden Clips.', 'Sin clips coincidentes.', 'Aucun clip correspondant.', '\u041d\u0435\u043c\u0430\u0454 \u0432\u0456\u0434\u043f\u043e\u0432\u0456\u0434\u043d\u0438\u0445 \u043a\u043b\u0456\u043f\u0456\u0432.')
        : fmt(t('ClipsEmpty'), settings.Hotkey);
      state.selectedClipPath = null;
      refreshInspector();
      return;
    }

    emptyEl.style.display = 'none';

    const selExists = state.selectedClipPath && clips.some(
      (c) => c.fullPath.toLowerCase() === state.selectedClipPath.toLowerCase()
    );
    if (!selExists) {
      state.selectedClipPath = clips[0].fullPath;
    }

    clips.forEach((clip) => {
      const isSel = state.selectedClipPath && clip.fullPath.toLowerCase() === state.selectedClipPath.toLowerCase();
      const row = el('div', `clip-row${isSel ? ' selected' : ''}`);
      row.tabIndex = 0;
      row.dataset.path = clip.fullPath;

      const thumbBox = el('div', 'clip-thumb-box');
      thumbBox.title = t('ClipsPlay');
      const fallback = el('span', 'thumb-fallback-icon');
      setIcon(fallback, 'Video', 18, 1.6);
      thumbBox.appendChild(fallback);

      if (clip.thumbUrl) {
        const img = document.createElement('img');
        img.src = clip.thumbUrl;
        img.alt = '';
        img.draggable = false;
        fallback.style.display = 'none';
        img.onerror = () => {
          img.style.display = 'none';
          fallback.style.display = 'flex';
        };
        thumbBox.appendChild(img);
      }

      const playOverlay = el('span', 'clip-play-overlay');
      setIcon(playOverlay, 'Play', 10, 1.5, true);
      thumbBox.appendChild(playOverlay);
      thumbBox.addEventListener('click', (ev) => {
        ev.stopPropagation();
        post('play_clip', { path: clip.fullPath });
      });

      const info = el('div', 'clip-info');
      info.appendChild(el('div', 'clip-name', clip.fileName));
      info.appendChild(el('div', 'clip-meta', `${clip.sizeMb.toFixed(1)} MB  \u2022  ${clip.modifiedDisplay}`));

      const actions = el('div', 'clip-actions');

      const revealBtn = el('button', 'clip-icon-btn');
      revealBtn.type = 'button';
      revealBtn.title = t('ClipsRevealBtn');
      setIcon(revealBtn, 'Folder', 13, 1.7);
      revealBtn.addEventListener('click', (ev) => {
        ev.stopPropagation();
        post('reveal_clip', { path: clip.fullPath });
      });

      const trimBtn = el('button', 'clip-icon-btn');
      trimBtn.type = 'button';
      trimBtn.title = t('ClipsTrimBtn');
      setIcon(trimBtn, 'Scissors', 13, 1.7);
      trimBtn.addEventListener('click', (ev) => {
        ev.stopPropagation();
        openTrimModal(clip.fullPath, clip.fileName);
      });

      const delBtn = el('button', 'clip-icon-btn danger');
      delBtn.type = 'button';
      delBtn.title = t('ClipsDelete');
      setIcon(delBtn, 'Trash', 13, 1.7);
      delBtn.addEventListener('click', (ev) => {
        ev.stopPropagation();
        openDeleteModal(clip.fullPath, clip.fileName);
      });

      actions.appendChild(revealBtn);
      actions.appendChild(trimBtn);
      actions.appendChild(delBtn);

      row.appendChild(thumbBox);
      row.appendChild(info);
      row.appendChild(actions);

      row.addEventListener('click', () => {
        state.selectedClipPath = clip.fullPath;
        updateClipRowSelection();
        refreshInspector();
      });
      row.addEventListener('dblclick', () => {
        post('play_clip', { path: clip.fullPath });
      });

      listEl.appendChild(row);
    });

    refreshInspector();
  }

  function updateClipRowSelection() {
    document.querySelectorAll('#clips-list .clip-row').forEach((row) => {
      const p = row.dataset.path || '';
      const isSel = state.selectedClipPath && p.toLowerCase() === state.selectedClipPath.toLowerCase();
      row.classList.toggle('selected', !!isSel);
    });
  }

  function refreshInspector() {
    if (!state.snapshot) return;
    const { clips, settings } = state.snapshot;
    const clip = state.selectedClipPath
      ? clips.find((c) => c.fullPath.toLowerCase() === state.selectedClipPath.toLowerCase())
      : null;

    const thumbBox = document.getElementById('inspector-thumb-box');
    const thumbImg = document.getElementById('inspector-thumb-img');
    const thumbFallback = document.getElementById('inspector-thumb-fallback');
    const titleEl = document.getElementById('inspector-title');
    const metaEl = document.getElementById('inspector-meta');
    const actionsEl = document.getElementById('inspector-clip-actions');

    document.getElementById('inspector-folder-path').textContent = settings.ClipsFolder || '';

    if (clip) {
      thumbBox.style.display = 'flex';
      if (clip.thumbUrl) {
        thumbImg.src = clip.thumbUrl;
        thumbImg.style.display = 'block';
        thumbFallback.style.display = 'none';
        thumbImg.onerror = () => {
          thumbImg.style.display = 'none';
          thumbFallback.style.display = 'flex';
        };
      } else {
        thumbImg.removeAttribute('src');
        thumbImg.style.display = 'none';
        thumbFallback.style.display = 'flex';
      }

      titleEl.textContent = clip.fileName;
      metaEl.textContent = `${clip.sizeMb.toFixed(1)} MB  \u2022  ${clip.modifiedDisplay}`;

      const playBtn = document.getElementById('insp-play-btn');
      playBtn.innerHTML = '';
      playBtn.appendChild(svgIcon('Play', 11, 1.5, true));
      playBtn.appendChild(document.createTextNode(t('ClipsPlay')));
      playBtn.onclick = () => post('play_clip', { path: clip.fullPath });

      const trimBtn = document.getElementById('insp-trim-btn');
      trimBtn.innerHTML = '';
      const trimIc = el('span', 'btn-icon');
      setIcon(trimIc, 'Scissors', 11, 1.75);
      trimBtn.appendChild(trimIc);
      trimBtn.appendChild(document.createTextNode(t('ClipsTrimBtn')));
      trimBtn.onclick = () => openTrimModal(clip.fullPath, clip.fileName);

      const expBtn = document.getElementById('insp-explorer-btn');
      expBtn.innerHTML = '';
      const expIc = el('span', 'btn-icon');
      setIcon(expIc, 'Folder', 11, 1.75);
      expBtn.appendChild(expIc);
      expBtn.appendChild(document.createTextNode('Explorer'));
      expBtn.onclick = () => post('reveal_clip', { path: clip.fullPath });

      actionsEl.style.display = 'flex';
    } else {
      thumbBox.style.display = 'none';
      thumbImg.removeAttribute('src');
      titleEl.textContent = t('VideoFolderTitle');
      metaEl.textContent = t('VideoFolderSub');
      actionsEl.style.display = 'none';
    }
  }

  // Shared Settings UI Builders
  function createSectionHeader(title, sub) {
    const wrap = el('div', 'section-header');
    wrap.appendChild(el('div', 'section-title', title));
    wrap.appendChild(el('div', 'section-sub', sub));
    return wrap;
  }

  function createSettingsCard() {
    return el('div', 'settings-card');
  }

  function createDivider() {
    return el('div', 'row-divider');
  }

  function createStackedBlock(label, desc, control) {
    const wrap = el('div', 'stacked-block');
    wrap.appendChild(el('div', 'setting-label', label));
    wrap.appendChild(el('div', 'setting-desc', desc));
    wrap.appendChild(control);
    return wrap;
  }

  function createSettingsRow(label, desc, control) {
    const row = el('div', 'setting-row');
    const text = el('div', 'setting-text');
    text.appendChild(el('div', 'setting-label', label));
    text.appendChild(el('div', 'setting-desc', desc));
    row.appendChild(text);
    row.appendChild(control);
    return row;
  }

  function createToggle(checked, onChange) {
    const btn = el('button', `rewind-toggle${checked ? ' checked' : ''}`);
    btn.type = 'button';
    btn.setAttribute('role', 'switch');
    btn.setAttribute('aria-checked', String(!!checked));
    btn.appendChild(el('span', 'toggle-knob'));
    let cur = !!checked;
    btn.addEventListener('click', () => {
      cur = !cur;
      btn.classList.toggle('checked', cur);
      btn.setAttribute('aria-checked', String(cur));
      onChange(cur);
    });
    return btn;
  }

  function createPills(items, onSelect) {
    const row = el('div', 'pills-row');
    items.forEach((item) => {
      const btn = el('button', `pill-btn${item.active ? ' active' : ''}`);
      btn.type = 'button';
      if (item.icon) {
        btn.appendChild(svgIcon(item.icon, 12.5, 1.8));
      }
      btn.appendChild(document.createTextNode(item.label));
      btn.addEventListener('click', () => onSelect(item.value));
      row.appendChild(btn);
    });
    return row;
  }

  function createCompactInput(value, suffix, widthPx, hint, onCommit, onLiveChange = null) {
    const wrap = el('div', 'compact-input-wrap');
    wrap.style.width = `${widthPx}px`;
    const input = document.createElement('input');
    input.type = 'text';
    input.value = String(value ?? '');
    input.title = hint || '';
    input.autocomplete = 'off';

    input.addEventListener('focus', () => input.select());
    input.addEventListener('input', () => {
      if (onLiveChange) onLiveChange(input.value, input);
    });
    input.addEventListener('blur', () => onCommit(input.value, input));
    input.addEventListener('keydown', (ev) => {
      if (ev.key === 'Enter') {
        onCommit(input.value, input);
        input.blur();
      }
    });

    wrap.appendChild(input);
    if (suffix) {
      wrap.appendChild(el('span', 'compact-input-suffix', suffix));
    }
    return wrap;
  }

  function closeAllDropdowns() {
    document.querySelectorAll('.dropdown-menu.open').forEach((m) => m.classList.remove('open'));
    state.openDropdown = null;
  }

  function createDropdown({ label, items, minWidth = 250, compact = false, alignRight = false, leadingIcon = null, onSelect }) {
    const wrap = el('div', 'dropdown-wrap');
    const btn = el('button', `dropdown-btn${compact ? ' compact' : ''}`);
    btn.type = 'button';
    if (minWidth) btn.style.minWidth = `${minWidth}px`;

    const left = el('span', 'dropdown-btn-left');
    if (leadingIcon) {
      const ic = el('span', 'dropdown-lead-icon');
      setIcon(ic, leadingIcon, 13, 1.75);
      left.appendChild(ic);
    }
    left.appendChild(el('span', 'dropdown-label', label));
    const chev = el('span', 'dropdown-chevron');
    setIcon(chev, 'ChevronDown', 12, 1.8);
    btn.appendChild(left);
    btn.appendChild(chev);

    const menu = el('div', `dropdown-menu${alignRight ? ' align-right' : ''}`);
    items.forEach((item) => {
      const row = el('button', `dropdown-item${item.selected ? ' selected' : ''}`);
      row.type = 'button';
      const check = el('span', 'dropdown-check');
      if (item.selected) setIcon(check, 'Check', 12, 2.2);
      row.appendChild(check);
      row.appendChild(el('span', 'dropdown-item-text', item.label));
      row.addEventListener('click', (ev) => {
        ev.stopPropagation();
        closeAllDropdowns();
        onSelect(item);
      });
      menu.appendChild(row);
    });

    btn.addEventListener('click', (ev) => {
      ev.stopPropagation();
      const wasOpen = menu.classList.contains('open');
      closeAllDropdowns();
      if (!wasOpen) {
        menu.classList.add('open');
        state.openDropdown = menu;
      }
    });

    wrap.appendChild(btn);
    wrap.appendChild(menu);
    return wrap;
  }

  function formatMonitorLabel(m, idx) {
    const primary = m.isPrimary ? ` (${t('ScreenPrimaryBadge')})` : '';
    return `${t('ScreenLabel')} ${idx + 1}: ${m.width}x${m.height}${primary}`;
  }

  function isMonitorSelected(m, idx, settings) {
    if (settings.SelectedDisplayDevice) {
      return m.deviceName.toLowerCase() === settings.SelectedDisplayDevice.toLowerCase();
    }
    return settings.SelectedDisplayIndex === idx || (m.isPrimary && settings.SelectedDisplayIndex <= 0);
  }

  function renderVideoWorkspace() {
    const container = document.getElementById('view-video');
    container.innerHTML = '';
    const { settings, system } = state.snapshot;

    container.appendChild(createSectionHeader(t('SectionHeaderVideo'), t('SectionHeaderVideoSub')));
    const cols = el('div', 'two-col-grid');

    // LEFT COLUMN
    const left = el('div', 'col-stack');
    const sourceCard = createSettingsCard();

    const monitors = system.monitors || [];
    let selectedMonitorLabel = t('ScreenPrimaryDefault');
    const monItems = monitors.map((m, idx) => {
      const selected = isMonitorSelected(m, idx, settings);
      const lbl = formatMonitorLabel(m, idx);
      if (selected) selectedMonitorLabel = lbl;
      return { label: lbl, selected, index: idx, deviceName: m.deviceName };
    });
    if (monItems.length > 0 && !monItems.some((x) => x.selected)) {
      selectedMonitorLabel = monItems[0].label;
      monItems[0].selected = true;
    }

    const screenDropdown = createDropdown({
      label: selectedMonitorLabel,
      items: monItems.length > 0 ? monItems : [{ label: t('ScreenPrimaryDefault'), selected: true, index: 0, deviceName: '' }],
      minWidth: 250,
      onSelect: (item) => {
        post('update_setting', { key: 'SelectedDisplay', index: item.index, deviceName: item.deviceName });
      },
    });
    sourceCard.appendChild(createStackedBlock(t('VideoScreenTitle'), t('VideoScreenSub'), screenDropdown));
    sourceCard.appendChild(createDivider());

    const enginePills = createPills(
      [
        { label: t('VideoEngineDda'), value: 'DirectX', active: settings.CaptureEngine !== 'GDI' },
        { label: t('VideoEngineGdi'), value: 'GDI', active: settings.CaptureEngine === 'GDI' },
      ],
      (val) => post('update_setting', { key: 'CaptureEngine', value: val })
    );
    sourceCard.appendChild(createStackedBlock(t('VideoEngineTitle'), t('VideoEngineSub'), enginePills));
    sourceCard.appendChild(createDivider());

    sourceCard.appendChild(createSettingsRow(
      t('VideoCursorTitle'),
      t('VideoCursorSub'),
      createToggle(settings.CaptureCursor, (val) => post('update_setting', { key: 'CaptureCursor', value: val }))
    ));
    left.appendChild(sourceCard);

    const gpuCard = createSettingsCard();
    const gpuBadge = el('div', 'info-badge-pill');
    gpuBadge.appendChild(svgIcon('Cpu', 13, 1.8));
    gpuBadge.appendChild(document.createTextNode(getEncoderDisplay()));
    gpuCard.appendChild(createStackedBlock(t('VideoGpuTitle'), t('VideoGpuSub'), gpuBadge));
    left.appendChild(gpuCard);

    // RIGHT COLUMN
    const right = el('div', 'col-stack');
    const encCard = createSettingsCard();

    const durControl = settings.AdvancedMode
      ? createCompactInput(settings.ClipDuration, 's', 116, t('CustomDurationHint'), (val, input) => {
          const clean = String(val || '').toLowerCase().replace('sek', '').replace('s', '').trim();
          const num = parseInt(clean, 10);
          if (!Number.isNaN(num)) {
            const clamped = Math.max(5, Math.min(600, num));
            post('update_setting', { key: 'ClipDuration', value: clamped });
            input.value = String(clamped);
          } else {
            input.value = String(settings.ClipDuration);
          }
        })
      : createPills(
          [15, 30, 60, 120].map((sec) => ({ label: `${sec}s`, value: sec, active: settings.ClipDuration === sec })),
          (val) => post('update_setting', { key: 'ClipDuration', value: val })
        );
    encCard.appendChild(createStackedBlock(t('VideoDurationTitle'), t('VideoDurationSub'), durControl));
    encCard.appendChild(createDivider());

    const fpsControl = settings.AdvancedMode
      ? createCompactInput(settings.Fps, 'FPS', 116, t('CustomFpsHint'), (val, input) => {
          const clean = String(val || '').toLowerCase().replace('fps', '').trim();
          const num = parseInt(clean, 10);
          if (!Number.isNaN(num)) {
            const clamped = Math.max(15, Math.min(360, num));
            post('update_setting', { key: 'Fps', value: clamped });
            input.value = String(clamped);
          } else {
            input.value = String(settings.Fps);
          }
        })
      : createPills(
          [30, 60, 120, 144].map((f) => ({ label: `${f} FPS`, value: f, active: settings.Fps === f })),
          (val) => post('update_setting', { key: 'Fps', value: val })
        );
    encCard.appendChild(createStackedBlock(t('VideoFpsTitle'), t('VideoFpsSub'), fpsControl));
    encCard.appendChild(createDivider());

    const bitrateControl = settings.AdvancedMode
      ? createCompactInput(String(settings.Bitrate || '12M').replace('M', ''), 'Mbps', 116, t('CustomBitrateHint'), (val, input) => {
          const clean = String(val || '').toLowerCase().replace('mbps', '').replace('m', '').trim();
          const num = parseInt(clean, 10);
          if (!Number.isNaN(num)) {
            const clamped = Math.max(2, Math.min(150, num));
            post('update_setting', { key: 'Bitrate', value: `${clamped}M` });
            input.value = String(clamped);
          } else {
            input.value = String(settings.Bitrate || '12M').replace('M', '');
          }
        })
      : createPills(
          ['8M', '12M', '16M'].map((b) => ({
            label: b.replace('M', ' Mbps'),
            value: b,
            active: settings.Bitrate === b,
          })),
          (val) => post('update_setting', { key: 'Bitrate', value: val })
        );
    encCard.appendChild(createStackedBlock(t('VideoBitrateTitle'), t('VideoBitrateSub'), bitrateControl));
    right.appendChild(encCard);

    const folderCard = createSettingsCard();
    const folderBody = el('div');
    folderBody.appendChild(el('div', 'folder-path-preview', settings.ClipsFolder || ''));
    const folderBtns = el('div', 'btn-row');

    const browseBtn = el('button', 'btn-secondary', t('VideoFolderBtn'));
    browseBtn.type = 'button';
    browseBtn.addEventListener('click', () => post('pick_clips_folder'));

    const openFldBtn = el('button', 'btn-secondary');
    openFldBtn.type = 'button';
    const fldIc = el('span', 'btn-icon');
    setIcon(fldIc, 'Folder', 13, 1.75);
    openFldBtn.appendChild(fldIc);
    openFldBtn.appendChild(document.createTextNode(t('ClipsRevealBtn')));
    openFldBtn.addEventListener('click', () => post('open_clips_folder'));

    folderBtns.appendChild(browseBtn);
    folderBtns.appendChild(openFldBtn);
    folderBody.appendChild(folderBtns);
    folderCard.appendChild(createStackedBlock(t('VideoFolderTitle'), t('VideoFolderSub'), folderBody));
    right.appendChild(folderCard);

    cols.appendChild(left);
    cols.appendChild(right);
    container.appendChild(cols);
  }

  function renderAudioWorkspace() {
    const container = document.getElementById('view-audio');
    container.innerHTML = '';
    const { settings, system } = state.snapshot;

    container.appendChild(createSectionHeader(t('SectionHeaderAudio'), t('SectionHeaderAudioSub')));
    const cols = el('div', 'two-col-grid');

    // LEFT COLUMN
    const left = el('div', 'col-stack');
    const audioCard = createSettingsCard();

    const mics = system.microphones && system.microphones.length > 0
      ? system.microphones
      : ['default'];
    const micItems = mics.map((m) => {
      const id = typeof m === 'string' ? m : (m.id || 'default');
      const name = typeof m === 'string'
        ? (m === 'default' ? t('AudioMicDefault') : m)
        : (m.name || t('AudioMicDefault'));
      return { id, label: name, selected: id === settings.SelectedMicId };
    });
    const activeMic = micItems.find((m) => m.selected) || micItems[0];
    if (activeMic) activeMic.selected = true;

    const micDropdown = createDropdown({
      label: activeMic ? activeMic.label : t('AudioMicDefault'),
      items: micItems,
      minWidth: 250,
      onSelect: (item) => post('update_setting', { key: 'SelectedMicId', value: item.id }),
    });
    audioCard.appendChild(createStackedBlock(t('AudioMicDeviceTitle'), t('AudioMicDeviceSub'), micDropdown));
    audioCard.appendChild(createDivider());

    const makeVolControl = (currentVal, settingKey) => {
      if (settings.AdvancedMode) {
        const applyVal = (raw) => {
          const clean = String(raw || '').toLowerCase().replace('%', '').trim();
          const num = parseInt(clean, 10);
          if (!Number.isNaN(num)) {
            const clamped = Math.max(0, Math.min(1000, num));
            settings[settingKey] = clamped;
            post('update_volumes', {
              systemVolumePercent: settings.SystemVolumePercent,
              micVolumePercent: settings.MicVolumePercent,
              save: true,
            });
            return clamped;
          }
          return null;
        };
        return createCompactInput(
          currentVal,
          '%',
          116,
          t('CustomVolumeHint'),
          (val, input) => {
            const applied = applyVal(val);
            input.value = String(applied !== null ? applied : settings[settingKey]);
          },
          (val) => {
            const clean = String(val || '').toLowerCase().replace('%', '').trim();
            const num = parseInt(clean, 10);
            if (!Number.isNaN(num)) {
              settings[settingKey] = Math.max(0, Math.min(1000, num));
              post('update_volumes', {
                systemVolumePercent: settings.SystemVolumePercent,
                micVolumePercent: settings.MicVolumePercent,
                save: false,
              });
            }
          }
        );
      }

      const row = el('div', 'slider-row');
      const slider = document.createElement('input');
      slider.type = 'range';
      slider.className = 'rewind-slider';
      slider.min = '0';
      slider.max = '150';
      slider.step = '5';
      slider.value = String(Math.min(150, currentVal));

      const lbl = el('span', 'slider-val-label', `${currentVal}%`);
      slider.addEventListener('input', () => {
        const val = parseInt(slider.value, 10);
        settings[settingKey] = val;
        lbl.textContent = `${val}%`;
        post('update_volumes', {
          systemVolumePercent: settings.SystemVolumePercent,
          micVolumePercent: settings.MicVolumePercent,
          save: false,
        });
      });
      slider.addEventListener('change', () => {
        const val = parseInt(slider.value, 10);
        settings[settingKey] = val;
        post('update_volumes', {
          systemVolumePercent: settings.SystemVolumePercent,
          micVolumePercent: settings.MicVolumePercent,
          save: true,
        });
      });
      row.appendChild(slider);
      row.appendChild(lbl);
      return row;
    };

    audioCard.appendChild(createStackedBlock(
      t('AudioSysVolTitle'),
      t('AudioSysVolSub'),
      makeVolControl(settings.SystemVolumePercent, 'SystemVolumePercent')
    ));
    audioCard.appendChild(createDivider());

    audioCard.appendChild(createStackedBlock(
      t('AudioMicVolTitle'),
      t('AudioMicVolSub'),
      makeVolControl(settings.MicVolumePercent, 'MicVolumePercent')
    ));
    audioCard.appendChild(createDivider());

    audioCard.appendChild(createSettingsRow(
      t('AudioSeparateTracksTitle'),
      t('AudioSeparateTracksSub'),
      createToggle(settings.SeparateAudioTracks, (val) => post('update_setting', { key: 'SeparateAudioTracks', value: val }))
    ));
    left.appendChild(audioCard);

    // RIGHT COLUMN
    const right = el('div', 'col-stack');
    const soundCard = createSettingsCard();

    soundCard.appendChild(createSettingsRow(
      t('AudioPlaySoundTitle'),
      t('AudioPlaySoundSub'),
      createToggle(settings.PlaySound, (val) => post('update_setting', { key: 'PlaySound', value: val }))
    ));
    soundCard.appendChild(createDivider());

    const presets = [
      { key: 'Default', label: t('SoundPresetDefault') },
      { key: 'Shutter', label: t('SoundPresetShutter') },
      { key: 'Ding', label: t('SoundPresetDing') },
      { key: 'Retro', label: t('SoundPresetRetro') },
      { key: 'Custom', label: t('SoundPresetCustom') },
    ];
    soundCard.appendChild(createStackedBlock(
      t('AudioPresetTitle'),
      t('AudioPresetSub'),
      createPills(
        presets.map((p) => ({ label: p.label, value: p.key, active: settings.SoundPreset === p.key })),
        (key) => post('update_setting', { key: 'SoundPreset', value: key })
      )
    ));
    soundCard.appendChild(createDivider());

    const customRow = el('div', 'custom-sound-row');
    const soundFileName = settings.CustomSoundPath
      ? settings.CustomSoundPath.split(/[/\\]/).pop()
      : t('SoundCustomEmpty');
    customRow.appendChild(el('span', 'custom-sound-name', soundFileName));
    const pickSoundBtn = el('button', 'btn-secondary', t('AudioCustomBtn'));
    pickSoundBtn.type = 'button';
    pickSoundBtn.addEventListener('click', () => post('pick_custom_sound'));
    customRow.appendChild(pickSoundBtn);
    soundCard.appendChild(createStackedBlock(t('AudioCustomTitle'), t('AudioCustomSub'), customRow));

    right.appendChild(soundCard);

    cols.appendChild(left);
    cols.appendChild(right);
    container.appendChild(cols);
  }

  function renderHotkeysWorkspace() {
    const container = document.getElementById('view-hotkeys');
    container.innerHTML = '';
    const { settings } = state.snapshot;

    container.appendChild(createSectionHeader(t('SectionHeaderHotkeys'), t('SectionHeaderHotkeysSub')));
    const cols = el('div', 'two-col-grid');

    // LEFT COLUMN
    const left = el('div', 'col-stack');
    const hkCard = createSettingsCard();

    const primaryHkCtrl = settings.AdvancedMode
      ? createCompactInput(settings.Hotkey, '', 150, t('CustomHotkeyHint'), (val, input) => {
          const clean = String(val || '').trim();
          if (clean) {
            post('update_setting', { key: 'Hotkey', value: clean.toUpperCase() });
          } else {
            input.value = settings.Hotkey;
          }
        })
      : createPills(
          ['F8', 'F9', 'F10', 'Alt+C'].map((hk) => ({ label: hk, value: hk, active: settings.Hotkey === hk })),
          (val) => post('update_setting', { key: 'Hotkey', value: val })
        );
    hkCard.appendChild(createStackedBlock(t('HotkeyTitle'), t('HotkeySub'), primaryHkCtrl));
    hkCard.appendChild(createDivider());

    const activeBadge = el('div', 'info-badge-pill');
    activeBadge.appendChild(svgIcon('Check', 12, 2.2));
    activeBadge.appendChild(document.createTextNode(t('HotkeyBadgeText')));
    hkCard.appendChild(createStackedBlock(t('HotkeyGlobalTitle'), t('HotkeyGlobalSub'), activeBadge));
    left.appendChild(hkCard);

    // RIGHT COLUMN
    const right = el('div', 'col-stack');
    const hk2Card = createSettingsCard();

    hk2Card.appendChild(createSettingsRow(
      t('HotkeySecondaryTitle'),
      t('HotkeySecondarySub'),
      createToggle(settings.SecondaryHotkeyEnabled, (val) => post('update_setting', { key: 'SecondaryHotkeyEnabled', value: val }))
    ));
    hk2Card.appendChild(createDivider());

    const secHkCtrl = settings.AdvancedMode
      ? createCompactInput(settings.SecondaryHotkey, '', 150, t('CustomHotkeyHint'), (val, input) => {
          const clean = String(val || '').trim();
          if (clean) {
            post('update_setting', { key: 'SecondaryHotkey', value: clean.toUpperCase() });
          } else {
            input.value = settings.SecondaryHotkey;
          }
        })
      : createPills(
          ['F7', 'F11', 'F12', 'Alt+F8'].map((sk) => ({ label: sk, value: sk, active: settings.SecondaryHotkey === sk })),
          (val) => post('update_setting', { key: 'SecondaryHotkey', value: val })
        );
    hk2Card.appendChild(createStackedBlock(t('HotkeySecondaryKeyTitle'), t('HotkeySecondaryKeySub'), secHkCtrl));
    hk2Card.appendChild(createDivider());

    const secDurCtrl = settings.AdvancedMode
      ? createCompactInput(settings.SecondaryClipDuration, 's', 116, t('CustomDurationHint'), (val, input) => {
          const clean = String(val || '').toLowerCase().replace('sek', '').replace('s', '').trim();
          const num = parseInt(clean, 10);
          if (!Number.isNaN(num)) {
            const clamped = Math.max(5, Math.min(600, num));
            post('update_setting', { key: 'SecondaryClipDuration', value: clamped });
            input.value = String(clamped);
          } else {
            input.value = String(settings.SecondaryClipDuration);
          }
        })
      : createPills(
          [60, 120, 180, 300].map((sd) => ({ label: `${sd}s`, value: sd, active: settings.SecondaryClipDuration === sd })),
          (val) => post('update_setting', { key: 'SecondaryClipDuration', value: val })
        );
    hk2Card.appendChild(createStackedBlock(t('HotkeySecondaryDurationTitle'), t('HotkeySecondaryDurationSub'), secDurCtrl));
    right.appendChild(hk2Card);

    cols.appendChild(left);
    cols.appendChild(right);
    container.appendChild(cols);
  }

  function renderSystemWorkspace() {
    const container = document.getElementById('view-system');
    container.innerHTML = '';
    const { settings, system, engine } = state.snapshot;

    container.appendChild(createSectionHeader(t('SectionHeaderSystem'), t('SectionHeaderSystemSub')));
    const cols = el('div', 'two-col-grid');

    // LEFT COLUMN
    const left = el('div', 'col-stack');

    const prefCard = createSettingsCard();
    const curLang = LANGUAGES.find((l) => l.code.toLowerCase() === (settings.Language || 'pl').toLowerCase()) || LANGUAGES[0];
    const langDropdown = createDropdown({
      label: curLang.label,
      items: LANGUAGES.map((l) => ({
        code: l.code,
        label: l.label,
        selected: l.code.toLowerCase() === curLang.code.toLowerCase(),
      })),
      minWidth: 168,
      compact: true,
      alignRight: true,
      leadingIcon: 'Globe',
      onSelect: (item) => post('set_language', { language: item.code }),
    });
    prefCard.appendChild(createSettingsRow(t('SystemLangTitle'), t('SystemLangSub'), langDropdown));
    prefCard.appendChild(createDivider());

    const isDark = (settings.Theme || 'Dark') !== 'Light';
    const themePills = createPills(
      [
        { label: t('ThemeDark'), value: 'Dark', icon: 'Moon', active: isDark },
        { label: t('ThemeLight'), value: 'Light', icon: 'Sun', active: !isDark },
      ],
      (val) => post('set_theme', { theme: val })
    );
    prefCard.appendChild(createSettingsRow(t('SystemThemeTitle'), t('SystemThemeSub'), themePills));
    prefCard.appendChild(createDivider());

    prefCard.appendChild(createSettingsRow(
      t('SystemHudTitle'),
      t('SystemHudSub'),
      createToggle(settings.ShowNotification, (val) => post('update_setting', { key: 'ShowNotification', value: val }))
    ));
    prefCard.appendChild(createDivider());

    prefCard.appendChild(createSettingsRow(
      t('AdvancedModeTitle'),
      t('AdvancedModeSub'),
      createToggle(settings.AdvancedMode, (val) => post('update_setting', { key: 'AdvancedMode', value: val }))
    ));
    left.appendChild(prefCard);

    const winCard = createSettingsCard();
    winCard.appendChild(createSettingsRow(
      t('SystemAutostartTitle'),
      t('SystemAutostartSub'),
      createToggle(!!system.autoStart, (val) => {
        state.forceSettingsSync = true;
        post('set_autostart', { enabled: val });
      })
    ));
    winCard.appendChild(createDivider());

    winCard.appendChild(createSettingsRow(
      t('SystemStartMinTitle'),
      t('SystemStartMinSub'),
      createToggle(settings.StartMinimized, (val) => post('update_setting', { key: 'StartMinimized', value: val }))
    ));
    winCard.appendChild(createDivider());

    winCard.appendChild(createSettingsRow(
      t('SystemDesktopShortcutTitle'),
      t('SystemDesktopShortcutSub'),
      createToggle(!!system.desktopShortcut, (val) => {
        state.forceSettingsSync = true;
        post('set_desktop_shortcut', { enabled: val });
      })
    ));
    winCard.appendChild(createDivider());

    winCard.appendChild(createSettingsRow(
      t('SystemStartMenuShortcutTitle'),
      t('SystemStartMenuShortcutSub'),
      createToggle(!!system.startMenuShortcut, (val) => {
        state.forceSettingsSync = true;
        post('set_start_menu_shortcut', { enabled: val });
      })
    ));
    left.appendChild(winCard);

    // RIGHT COLUMN
    const right = el('div', 'col-stack');
    const storageCard = createSettingsCard();

    storageCard.appendChild(createSettingsRow(
      t('StorageLimitToggle'),
      t('StorageSub'),
      createToggle(settings.StorageLimitEnabled, (val) => post('update_setting', { key: 'StorageLimitEnabled', value: val }))
    ));
    storageCard.appendChild(createDivider());

    storageCard.appendChild(createStackedBlock(
      t('StorageTitle'),
      t('StorageMaxSizeSub'),
      createPills(
        [10, 25, 50, 100].map((g) => ({ label: `${g} GB`, value: g, active: settings.MaxStorageLimitGB === g })),
        (val) => post('update_setting', { key: 'MaxStorageLimitGB', value: val })
      )
    ));
    storageCard.appendChild(createDivider());

    const disabledLbl = t('StorageDisabled');
    const daysFmt = t('StorageDaysFormat');
    storageCard.appendChild(createStackedBlock(
      t('StorageAgeTitle'),
      t('StorageAgeSub'),
      createPills(
        [0, 7, 14, 30, 60].map((a) => ({
          label: a === 0 ? disabledLbl : fmt(daysFmt, a),
          value: a,
          active: settings.MaxClipAgeDays === a,
        })),
        (val) => post('update_setting', { key: 'MaxClipAgeDays', value: val })
      )
    ));
    storageCard.appendChild(createDivider());

    const toggleBufBtn = el('button', 'btn-secondary', engine.isRecording ? t('TrayPauseBuffer') : t('TrayResumeBuffer'));
    toggleBufBtn.type = 'button';
    toggleBufBtn.addEventListener('click', () => post('toggle_buffer'));
    storageCard.appendChild(createSettingsRow(t('SystemBufferActivityTitle'), t('SystemBufferActivitySub'), toggleBufBtn));
    right.appendChild(storageCard);

    const aboutCard = createSettingsCard();
    aboutCard.appendChild(createSettingsRow(
      t('AboutVersionTitle'),
      t('AboutVersionSub'),
      el('span', 'about-val', 'Rewind v0.3')
    ));
    aboutCard.appendChild(createDivider());
    aboutCard.appendChild(createSettingsRow(
      t('AboutGpuTitle'),
      t('AboutGpuSub'),
      el('span', 'about-val accent', getEncoderDisplay())
    ));
    aboutCard.appendChild(createDivider());
    aboutCard.appendChild(createSettingsRow(
      t('AboutAudioTitle'),
      t('AboutAudioSub'),
      el('span', 'about-val', `WASAPI Stereo ${getAudioSampleRateLabel()}`)
    ));
    right.appendChild(aboutCard);

    cols.appendChild(left);
    cols.appendChild(right);
    container.appendChild(cols);
  }

  function renderSettingsWorkspaces(force = false) {
    if (!state.snapshot) return;
    const keyObj = {
      settings: state.snapshot.settings,
      system: state.snapshot.system,
      enc: state.snapshot.engine.activeEncoderDisplay,
      hz: state.snapshot.engine.activeAudioSampleRate,
      rec: state.snapshot.engine.isRecording,
    };
    const nextKey = JSON.stringify(keyObj);
    if (!force && nextKey === state.renderedSettingsKey) return;
    state.renderedSettingsKey = nextKey;

    renderVideoWorkspace();
    renderAudioWorkspace();
    renderHotkeysWorkspace();
    renderSystemWorkspace();
  }

  function switchTab(index) {
    if (index < 0 || index > 4) index = 0;
    state.activeTab = index;
    closeAllDropdowns();

    document.querySelectorAll('#sidebar-nav .nav-btn').forEach((btn) => {
      btn.classList.toggle('active', Number(btn.dataset.tab) === index);
    });

    const viewIds = ['view-clips', 'view-video', 'view-audio', 'view-hotkeys', 'view-system'];
    viewIds.forEach((id, i) => {
      document.getElementById(id).classList.toggle('active', i === index);
    });

    post('switch_tab', { index });
  }

  // Modals
  function openTrimModal(filePath, fileName) {
    state.trimTargetPath = filePath;
    state.trimBusy = false;
    document.getElementById('trim-modal-title').textContent = t('TrimDialogTitle');
    document.getElementById('trim-modal-filename').textContent = fileName;
    document.getElementById('trim-start-label').textContent = t('TrimStartLabel');
    document.getElementById('trim-end-label').textContent = t('TrimEndLabel');
    document.getElementById('trim-cancel-btn').textContent = t('TrimCancelBtn');
    const saveBtn = document.getElementById('trim-save-btn');
    saveBtn.textContent = t('TrimSaveBtn');
    saveBtn.disabled = false;
    document.getElementById('trim-cancel-btn').disabled = false;
    document.getElementById('trim-close-btn').disabled = false;
    const startInp = document.getElementById('trim-start-input');
    const endInp = document.getElementById('trim-end-input');
    startInp.value = '0';
    endInp.value = '15';
    startInp.disabled = false;
    endInp.disabled = false;
    const errEl = document.getElementById('trim-error-text');
    errEl.style.display = 'none';
    errEl.textContent = '';

    document.getElementById('trim-modal-backdrop').style.display = 'flex';
    startInp.focus();
    startInp.select();
  }

  function closeTrimModal() {
    if (state.trimBusy) return;
    state.trimTargetPath = null;
    document.getElementById('trim-modal-backdrop').style.display = 'none';
  }

  function submitTrim() {
    if (state.trimBusy || !state.trimTargetPath) return;
    const startRaw = document.getElementById('trim-start-input').value.replace(',', '.').trim();
    const endRaw = document.getElementById('trim-end-input').value.replace(',', '.').trim();
    const startSec = Number.parseFloat(startRaw);
    const endSec = Number.parseFloat(endRaw);
    const errEl = document.getElementById('trim-error-text');

    if (Number.isNaN(startSec) || startSec < 0) {
      errEl.textContent = t('TrimInvalidStart');
      errEl.style.display = 'block';
      return;
    }
    if (Number.isNaN(endSec) || endSec <= startSec) {
      errEl.textContent = t('TrimInvalidEnd');
      errEl.style.display = 'block';
      return;
    }

    errEl.style.display = 'none';
    state.trimBusy = true;
    const saveBtn = document.getElementById('trim-save-btn');
    saveBtn.disabled = true;
    saveBtn.textContent = t('TrimProcessing');
    document.getElementById('trim-cancel-btn').disabled = true;
    document.getElementById('trim-close-btn').disabled = true;
    document.getElementById('trim-start-input').disabled = true;
    document.getElementById('trim-end-input').disabled = true;

    post('trim_clip', { path: state.trimTargetPath, startSec, endSec });
  }

  function openDeleteModal(filePath, fileName) {
    state.deleteTargetPath = filePath;
    document.getElementById('delete-modal-title').textContent = t('ClipsDeleteTitle');
    document.getElementById('delete-confirm-text').textContent = fmt(t('ClipsDeleteConfirm'), fileName);
    document.getElementById('delete-cancel-btn').textContent = t('TrimCancelBtn');
    document.getElementById('delete-confirm-btn').textContent = t('ClipsDelete');
    document.getElementById('delete-modal-backdrop').style.display = 'flex';
  }

  function closeDeleteModal() {
    state.deleteTargetPath = null;
    document.getElementById('delete-modal-backdrop').style.display = 'none';
  }

  // Event Receiver from Rust Backend
  window.__rewindReceive = (msg) => {
    if (!msg || typeof msg !== 'object') return;

    if (msg.type === 'state' && msg.snapshot) {
      const prevLang = state.snapshot?.settings?.Language;
      const forceSync = state.forceSettingsSync;
      state.forceSettingsSync = false;
      state.snapshot = msg.snapshot;
      applyThemeVisuals();
      updateShellChrome();
      renderClipsList();
      renderSettingsWorkspaces(forceSync || prevLang !== msg.snapshot.settings?.Language);
    } else if (msg.type === 'play_intro') {
      playIntroAnimationOnce();
    } else if (msg.type === 'status') {
      if (state.snapshot) {
        state.snapshot.engine.isRecording = !!msg.recording;
        if (msg.engine) state.snapshot.engine = msg.engine;
        updateShellChrome();
        renderSettingsWorkspaces(true);
      }
    } else if (msg.type === 'clip_saving') {
      state.isSavingClip = true;
      state.toastMode = 'saving';
      state.toastDuration = msg.duration || state.snapshot?.settings?.ClipDuration || 30;
      updateShellChrome();
    } else if (msg.type === 'clip_saved') {
      state.isSavingClip = false;
      state.lastSavedClipPath = msg.path || '';
      state.selectedClipPath = msg.path || state.selectedClipPath;
      state.toastMode = 'saved';
      state.toastFileName = msg.fileName || (msg.path || '').split(/[/\\]/).pop() || '';
      state.toastDuration = msg.duration || state.snapshot?.settings?.ClipDuration || 30;
      state.toastClipPath = msg.path || '';
      updateShellChrome();
    } else if (msg.type === 'thumb_ready') {
      if (state.snapshot && Array.isArray(state.snapshot.clips)) {
        const target = state.snapshot.clips.find(
          (c) => c.fullPath.toLowerCase() === String(msg.clipPath || '').toLowerCase()
        );
        if (target) {
          target.thumbUrl = msg.thumbUrl;
          renderClipsList();
        }
      }
    } else if (msg.type === 'trim_result') {
      state.trimBusy = false;
      if (msg.ok) {
        document.getElementById('trim-modal-backdrop').style.display = 'none';
        state.trimTargetPath = null;
        if (msg.outPath) {
          state.selectedClipPath = msg.outPath;
          state.lastSavedClipPath = msg.outPath;
          state.toastMode = 'trimmed';
          state.toastFileName = msg.outPath.split(/[/\\]/).pop() || '';
          state.toastClipPath = msg.outPath;
          renderToastBanner();
        }
      } else {
        document.getElementById('trim-save-btn').disabled = false;
        document.getElementById('trim-save-btn').textContent = t('TrimSaveBtn');
        document.getElementById('trim-cancel-btn').disabled = false;
        document.getElementById('trim-close-btn').disabled = false;
        document.getElementById('trim-start-input').disabled = false;
        document.getElementById('trim-end-input').disabled = false;
        const errEl = document.getElementById('trim-error-text');
        errEl.textContent = msg.error || t('TrimError');
        errEl.style.display = 'block';
      }
    } else if (msg.type === 'error') {
      state.isSavingClip = false;
      if (state.toastMode === 'saving') {
        state.toastMode = 'none';
      }
      updateShellChrome();
    }
  };

  function wireStaticListeners() {
    // Window drag on top bar
    document.getElementById('top-bar').addEventListener('mousedown', (ev) => {
      if (ev.button !== 0) return;
      if (ev.target.closest('button')) return;
      if (ev.target.closest('[data-drag="true"]')) {
        post('drag_window');
      }
    });

    document.getElementById('btn-theme').addEventListener('click', () => {
      const isDark = (state.snapshot?.settings?.Theme || 'Dark') !== 'Light';
      post('set_theme', { theme: isDark ? 'Light' : 'Dark' });
    });

    document.getElementById('btn-minimize').addEventListener('click', () => post('minimize'));
    document.getElementById('btn-close').addEventListener('click', () => post('close'));

    document.querySelectorAll('#sidebar-nav .nav-btn').forEach((btn) => {
      btn.addEventListener('click', () => switchTab(Number(btn.dataset.tab)));
    });

    document.getElementById('header-status-pill').addEventListener('click', () => post('toggle_buffer'));
    document.getElementById('btn-dock-toggle-buffer').addEventListener('click', () => post('toggle_buffer'));
    document.getElementById('btn-save-replay').addEventListener('click', () => post('save_clip', { durationOverride: null }));
    document.getElementById('btn-save-long').addEventListener('click', () => {
      const dur = state.snapshot?.settings?.SecondaryClipDuration || 120;
      post('save_clip', { durationOverride: dur });
    });

    const searchInput = document.getElementById('clips-search-input');
    const searchClear = document.getElementById('clips-search-clear');
    searchInput.addEventListener('input', () => {
      const q = searchInput.value || '';
      searchClear.style.display = q.length > 0 ? 'flex' : 'none';
      post('search_clips', { query: q });
    });
    searchClear.addEventListener('click', () => {
      searchInput.value = '';
      searchClear.style.display = 'none';
      post('search_clips', { query: '' });
      searchInput.focus();
    });

    document.getElementById('btn-toolbar-open-folder').addEventListener('click', () => post('open_clips_folder'));
    document.getElementById('insp-open-folder-btn').addEventListener('click', () => post('open_clips_folder'));
    document.getElementById('inspector-thumb-box').addEventListener('click', () => {
      if (state.selectedClipPath) post('play_clip', { path: state.selectedClipPath });
    });
    document.getElementById('toast-open-btn').addEventListener('click', () => {
      if (state.toastClipPath || state.lastSavedClipPath) {
        post('play_clip', { path: state.toastClipPath || state.lastSavedClipPath });
      }
    });

    // Modals
    document.getElementById('trim-close-btn').addEventListener('click', closeTrimModal);
    document.getElementById('trim-cancel-btn').addEventListener('click', closeTrimModal);
    document.getElementById('trim-save-btn').addEventListener('click', submitTrim);
    document.getElementById('trim-modal-backdrop').addEventListener('click', (ev) => {
      if (ev.target === ev.currentTarget) closeTrimModal();
    });

    document.getElementById('delete-close-btn').addEventListener('click', closeDeleteModal);
    document.getElementById('delete-cancel-btn').addEventListener('click', closeDeleteModal);
    document.getElementById('delete-confirm-btn').addEventListener('click', () => {
      const target = state.deleteTargetPath;
      closeDeleteModal();
      if (target) {
        if (state.selectedClipPath && state.selectedClipPath.toLowerCase() === target.toLowerCase()) {
          state.selectedClipPath = null;
        }
        post('delete_clip', { path: target });
      }
    });
    document.getElementById('delete-modal-backdrop').addEventListener('click', (ev) => {
      if (ev.target === ev.currentTarget) closeDeleteModal();
    });

    document.addEventListener('click', () => closeAllDropdowns());

    document.addEventListener('keydown', (ev) => {
      const activeEl = document.activeElement;
      const isInput = activeEl && (activeEl.tagName === 'INPUT' || activeEl.tagName === 'TEXTAREA');

      if (ev.key === 'Escape') {
        if (state.openDropdown) {
          closeAllDropdowns();
          ev.preventDefault();
          return;
        }
        if (document.getElementById('trim-modal-backdrop').style.display !== 'none') {
          closeTrimModal();
          ev.preventDefault();
          return;
        }
        if (document.getElementById('delete-modal-backdrop').style.display !== 'none') {
          closeDeleteModal();
          ev.preventDefault();
          return;
        }
        if (isInput) {
          activeEl.blur();
          ev.preventDefault();
          return;
        }
        post('hide_window');
        ev.preventDefault();
        return;
      }

      if (isInput) return;

      if (ev.key === 'Delete' && state.activeTab === 0 && state.selectedClipPath) {
        const clip = state.snapshot?.clips?.find(
          (c) => c.fullPath.toLowerCase() === state.selectedClipPath.toLowerCase()
        );
        if (clip) {
          openDeleteModal(clip.fullPath, clip.fileName);
          ev.preventDefault();
        }
      }
    });
  }

  document.addEventListener('DOMContentLoaded', () => {
    initStaticIcons();
    wireStaticListeners();
    post('init');
  });
})();
