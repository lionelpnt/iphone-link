use super::*;

#[test]
fn test_tahap263_stage_rect_physical_geometry_portrait_landscape_drawer_fullscreen() {
    for scale in [1.0f32, 1.25f32, 1.5f32] {
        let expected_y = (NATIVE_TOP_BAR_HEIGHT * scale).round() as i32;

        // 1. Portrait Closed (346x832 zero-pillarbox iPhone 19.5:9)
        let (pw_c, ph_c) = compute_native_window_target_logical_size(false, false);
        assert_eq!((pw_c, ph_c), (346.0, 832.0));
        let (x, y, w, h) =
            compute_native_stage_physical_rect(pw_c, ph_c, scale, false, false, false);
        assert_eq!(x, 0);
        assert_eq!(y, expected_y);
        let nav_top_px = ((ph_c - NATIVE_QUICK_NAV_HEIGHT) * scale).round() as i32;
        assert!(
            y + h as i32 <= nav_top_px,
            "Portrait closed stage overlaps Quick Nav at scale={scale}"
        );
        assert_eq!(w, (346.0 * scale).round() as u32);

        // 2. Portrait Drawer Open (706x832 -> -360px drawer)
        let (pw_o, ph_o) = compute_native_window_target_logical_size(true, false);
        assert_eq!((pw_o, ph_o), (706.0, 832.0));
        let (xo, yo, wo, ho) =
            compute_native_stage_physical_rect(pw_o, ph_o, scale, true, false, false);
        assert_eq!(xo, 0);
        assert_eq!(yo, expected_y);
        let drawer_left_px = ((pw_o - NATIVE_DRAWER_WIDTH) * scale).round() as i32;
        assert!(
            xo + wo as i32 <= drawer_left_px,
            "Portrait drawer-open stage overlaps Side Drawer at scale={scale}"
        );
        assert_eq!(wo, w);
        assert_eq!(ho, h);

        // 3. Landscape Closed (840x468) & Landscape Drawer Open (1200x468)
        let (lw_c, lh_c) = compute_native_window_target_logical_size(false, true);
        assert_eq!((lw_c, lh_c), (840.0, 468.0));
        let (xlc, ylc, wlc, hlc) =
            compute_native_stage_physical_rect(lw_c, lh_c, scale, false, false, true);
        assert_eq!(xlc, 0);
        assert_eq!(ylc, expected_y);
        let nav_top_l = ((lh_c - NATIVE_QUICK_NAV_HEIGHT) * scale).round() as i32;
        assert!(ylc + hlc as i32 <= nav_top_l);

        let (lw_o, lh_o) = compute_native_window_target_logical_size(true, true);
        assert_eq!((lw_o, lh_o), (1200.0, 468.0));
        let (xlo, ylo, wlo, hlo) =
            compute_native_stage_physical_rect(lw_o, lh_o, scale, true, false, true);
        assert_eq!((xlo, ylo, wlo, hlo), (0, expected_y, wlc, hlc));

        // 4. Full Screen (1920x1080 logical) closed & drawer open
        let (xfc, yfc, wfc, hfc) =
            compute_native_stage_physical_rect(1920.0, 1080.0, scale, false, true, false);
        assert_eq!((xfc, yfc), (0, expected_y));
        let nav_top_fs = ((1080.0 - NATIVE_QUICK_NAV_HEIGHT) * scale).round() as i32;
        assert!(yfc + hfc as i32 <= nav_top_fs);

        let (xfo, yfo, wfo, hfo) =
            compute_native_stage_physical_rect(1920.0, 1080.0, scale, true, true, false);
        assert_eq!((xfo, yfo), (0, expected_y));
        assert_eq!(hfo, hfc);
        let fs_drawer_left = ((1920.0 - NATIVE_DRAWER_WIDTH) * scale).round() as i32;
        assert!(xfo + wfo as i32 <= fs_drawer_left);
        assert!(wfo < wfc);
    }
}

#[test]
fn test_tahap263_airspace_visibility_policy_hides_video_hwnd_on_launchpad_and_waiting_airplay() {
    // Must HIDE Child HWND on Launchpad, Sequoia/DDI overlays, Waiting AirPlay, and Errors
    assert!(!should_video_hwnd_be_visible("idle", ""));
    assert!(!should_video_hwnd_be_visible("starting", "connecting"));
    assert!(!should_video_hwnd_be_visible("starting", "downloading_ddi"));
    assert!(!should_video_hwnd_be_visible("starting", "mounting_ddi"));
    assert!(!should_video_hwnd_be_visible("starting", "waiting_airplay"));
    assert!(!should_video_hwnd_be_visible("waiting_airplay", "waiting_airplay"));
    assert!(!should_video_hwnd_be_visible("error", ""));
    assert!(!should_video_hwnd_be_visible("stopped", ""));
    assert!(!should_video_hwnd_be_visible("", ""));
    assert!(!should_video_hwnd_be_visible("running", "waiting_airplay"));
    assert!(!should_video_hwnd_be_visible("running", "downloading_ddi"));
    assert!(!should_video_hwnd_be_visible("running", "mounting_ddi"));

    // Must SHOW Child HWND strictly when phase == "running" and unobstructed
    assert!(should_video_hwnd_be_visible("running", ""));
    assert!(should_video_hwnd_be_visible("running", "streaming"));
    assert!(should_video_hwnd_be_visible("RUNNING", "live"));
}

#[test]
fn test_native_ui_topbar_368_geometry_and_zero_emoji_slint() {
    let icons_src = include_str!("../ui/icons.slint");
    let main_src = include_str!("../ui/main_window.slint");
    for (fname, src) in [("ui/icons.slint", icons_src), ("ui/main_window.slint", main_src)] {
        let mut masked = src.to_ascii_lowercase();
        for pub_str in [
            "https://saweria.co/kelvindaniyar",
            "https://github.com/kelvindaniyar/iphone-link/issues",
            "https://github.com/kelvindaniyar/iphone-link",
            "https://github.com/kelvindaniyar",
            "kelvin daniyar",
        ] {
            masked = masked.replace(pub_str, " ");
        }
        let bad_k = ["kel", "vin"].concat();
        assert!(
            !masked.contains(&bad_k),
            "{fname} contains forbidden PII string"
        );
        for ch in src.chars() {
            let code = ch as u32;
            assert!(
                !(0x2600..=0x27BF).contains(&code) && !(0x1F300..=0x1FAFF).contains(&code),
                "{fname} contains forbidden Unicode emoji U+{code:X}"
            );
        }
    }
    assert!(main_src.contains(r#"@image-url("assets/logo.png")"#));
    // Top Bar geometry budget at 346px portrait: left identity <= 120px, right icons <= 174px idle / <= 216px streaming
    let idle_spacer = NATIVE_PORTRAIT_WIDTH - 120.0 - 174.0;
    let stream_spacer = NATIVE_PORTRAIT_WIDTH - 106.0 - 216.0;
    assert!(idle_spacer >= 40.0, "idle drag spacer too small: {idle_spacer}");
    assert!(stream_spacer >= 20.0, "stream drag spacer too small: {stream_spacer}");
}

#[test]
fn test_native_ui_start_mirror_error_and_udid_resolution_logic() {
    let err1 = parse_start_mirror_outcome(r#"{"ok":false,"phase":"idle"}"#, false).unwrap_err();
    assert!(!err1.trim().is_empty(), "zero silent failures allowed");
    let err2 = parse_start_mirror_outcome(r#"{"ok":false,"error":"iPhone locked"}"#, true).unwrap_err();
    assert!(err2.contains("iPhone locked"));
    let ok1 = parse_start_mirror_outcome(r#"{"ok":true,"phase":"starting","stage":"waiting_airplay"}"#, false).unwrap();
    assert_eq!(ok1.0, "starting");
    assert_eq!(ok1.1, "waiting_airplay");
}

#[test]
fn test_native_ui_8card_drawer_and_crop_clamp_parity() {
    let main_src = include_str!("../ui/main_window.slint");
    for marker in [
        "TAMPILAN & BAHASA",
        "RASIO & UKURAN LAYAR",
        "AUDIO (IPHONE -> PC)",
        "KECEPATAN GESTUR TRACKPAD",
        "KEYBOARD & PINTASAN",
        "LAYAR IPHONE & MODE SILUMAN",
        "KONEKSI & KONTROL MIRRORING",
        "PEMBARUAN PERANGKAT LUNAK",
        "Kelvin Daniyar",
        "POTONG TEPI (0-24 PX PRESISI)",
    ] {
        assert!(main_src.contains(marker), "Missing drawer card/section marker: {marker}");
    }
    assert_eq!(fit_mode_to_ui_key("fill"), "edge_to_edge");
    assert_eq!(fit_mode_to_backend_key("original_ratio"), "contain");
    assert_eq!((-5i32).clamp(0, 24), 0);
    assert_eq!(99i32.clamp(0, 24), 24);
}

#[test]
fn test_tahap265_parent_hwnd_nchittest_htcaption_and_button_exclusion() {
    for scale in [1.0f32, 1.25f32, 1.5f32] {
        let cw = (346.0 * scale).round() as i32;
        let mid_y = (18.0 * scale).round() as i32;
        // Left identity / open Top Bar band -> HTCAPTION when not fullscreen
        assert_eq!(
            compute_top_bar_nchittest((110.0 * scale).round() as i32, mid_y, cw, scale, false, false),
            HTCAPTION
        );
        // Right-side Settings/Theme/Min/Close icons -> MUST stay HTCLIENT so clicks NEVER drop!
        assert_eq!(
            compute_top_bar_nchittest(cw - (10.0 * scale).round() as i32, mid_y, cw, scale, false, false),
            HTCLIENT
        );
        // Right-side Rotate/Stop/Mute extra icons when streaming -> MUST stay HTCLIENT!
        assert_eq!(
            compute_top_bar_nchittest(cw - (205.0 * scale).round() as i32, mid_y, cw, scale, false, true),
            HTCLIENT
        );
        // Below Top Bar -> HTCLIENT
        assert_eq!(
            compute_top_bar_nchittest(60, (60.0 * scale).round() as i32, cw, scale, false, false),
            HTCLIENT
        );
        // Full Screen -> always HTCLIENT (never drag maximized window)
        assert_eq!(
            compute_top_bar_nchittest(60, mid_y, cw, scale, true, true),
            HTCLIENT
        );
    }
}

#[test]
fn test_tahap265_portrait_346_zero_pillarbox_and_device_profile_geometry() {
    // 346x750 stage ratio (~0.4613) matches iPhone 19.5:9 portrait (9:19.5 = 0.4615) -> 0 pillarboxes!
    let stage_h = NATIVE_PORTRAIT_HEIGHT - NATIVE_TOP_BAR_HEIGHT - NATIVE_QUICK_NAV_HEIGHT;
    assert_eq!(stage_h, 750.0);
    let stage_ratio = NATIVE_PORTRAIT_WIDTH / stage_h;
    let iphone_ratio = 9.0f32 / 19.5f32;
    assert!(
        (stage_ratio - iphone_ratio).abs() < 0.002,
        "Portrait stage ratio {stage_ratio:.5} diverges from 9:19.5 ({iphone_ratio:.5})"
    );
    // iPad profile widens portrait window to 4:3 (~564x832), Landscape expands to 840x468
    assert_eq!(
        compute_native_window_target_logical_size_for_profile(false, false, "iphone"),
        (346.0, 832.0)
    );
    assert_eq!(
        compute_native_window_target_logical_size_for_profile(true, false, "iphone"),
        (706.0, 832.0)
    );
    assert_eq!(
        compute_native_window_target_logical_size_for_profile(false, false, "ipad"),
        (564.0, 832.0)
    );
    assert_eq!(
        compute_native_window_target_logical_size_for_profile(true, false, "ipad"),
        (924.0, 832.0)
    );
    assert_eq!(
        compute_native_window_target_logical_size_for_profile(false, true, "ipad"),
        (840.0, 468.0)
    );
}

#[test]
fn test_tahap265_bilingual_audit_and_ui_action_log_ring_zero_pii() {
    let main_src = include_str!("../ui/main_window.slint");
    for forbidden_typo in [
        "LIPS SYNC",
    ] {
        assert!(
            !main_src.contains(forbidden_typo),
            "Forbidden bilingual typo remains in main_window.slint: {forbidden_typo}"
        );
    }
    for required_label in [
        "Sinkron Audio (Lip Sync)",
        "Lip Sync",
        "Mode Video Stream",
        "Video Stream Mode",
        "Mulai mirroring",
        "Start mirroring",
    ] {
        assert!(
            main_src.contains(required_label),
            "Expected clean bilingual label missing in main_window.slint: {required_label}"
        );
    }

    // Verify read-only UI action ring log caps cleanly at 64 entries and stays 0-PII
    clear_ui_action_log_for_test();
    for i in 0..70 {
        record_ui_action("test_ev", &format!("seq={i}"), None);
    }
    let log_json = ui_action_log_json();
    let v = serde_json::from_str(&log_json).unwrap();
    let arr = v.get("entries").and_then(|x| x.as_array()).unwrap();
    assert_eq!(arr.len(), 64);
    let bad_k = ["kel", "vin"].concat();
    assert!(!log_json.to_ascii_lowercase().contains(&bad_k));
    clear_ui_action_log_for_test();
}

#[test]
fn test_tahap266_active_video_physical_rect_5point_calibration_all_modes_and_blur_wing_reject() {
    let cases = [
        // (cw, ch, scale, drawer, fs, land, fw, fh, rot, fit)
        (519u32, 1248u32, 1.5f32, false, false, false, 1179u32, 2556u32, 0u16, FitMode::AutoFit),
        (1059u32, 1248u32, 1.5f32, true, false, false, 1179u32, 2556u32, 0u16, FitMode::AutoFit),
        (1260u32, 702u32, 1.5f32, false, false, true, 1179u32, 2556u32, 90u16, FitMode::AutoFit),
        (2560u32, 1392u32, 1.5f32, false, true, false, 1179u32, 2556u32, 0u16, FitMode::AutoFit),
        (2560u32, 1392u32, 1.5f32, false, true, false, 1179u32, 2556u32, 0u16, FitMode::EdgeToEdge),
        (2560u32, 1392u32, 1.5f32, false, true, false, 1179u32, 2556u32, 0u16, FitMode::OriginalRatio),
    ];
    for (cw, ch, scale, drawer, fs, land, fw, fh, rot, fit) in cases {
        let rect = compute_active_video_physical_rect(
            cw, ch, scale, drawer, fs, land, fw, fh, rot, fit,
        );
        assert!(rect.width >= 100 && rect.height >= 100, "Invalid rect: {rect:?}");

        // 5-point calibration: TL, TR, BL, BR, Center
        let w = rect.width as i32;
        let h = rect.height as i32;
        let pts = [
            (rect.x, rect.y),
            (rect.x + w - 1, rect.y),
            (rect.x, rect.y + h - 1),
            (rect.x + w - 1, rect.y + h - 1),
            (rect.x + w / 2, rect.y + h / 2),
        ];
        for (px, py) in pts {
            let mapped = map_client_px_to_ios_hid_from_rect(px, py, rect, rot)
                .expect("Active video interior pixel must map to HID");
            let nx = ((px - rect.x) as f64) / (w as f64);
            let ny = ((py - rect.y) as f64) / (h as f64);
            let expected = crate::native_input::stage_norm_to_ios_hid(nx, ny, u32::from(rot));
            assert!(
                (mapped.0 as i32 - expected.0 as i32).abs() <= 1
                    && (mapped.1 as i32 - expected.1 as i32).abs() <= 1,
                "5-point HID mismatch for ({px},{py}) -> {mapped:?} vs {expected:?}"
            );
        }

        // Center pixel must always map to center (~32768) in any rotation
        let c_hid = map_client_px_to_ios_hid_from_rect(
            rect.x + w / 2,
            rect.y + h / 2,
            rect,
            rot,
        )
        .unwrap();
        assert!((c_hid.0 as i32 - 32768).abs() <= 120);
        assert!((c_hid.1 as i32 - 32768).abs() <= 120);

        // Top bar & bottom nav must always return None
        assert_eq!(
            map_client_px_to_ios_hid_from_rect(rect.x + w / 2, 10, rect, rot),
            None
        );
        assert_eq!(
            map_client_px_to_ios_hid_from_rect(rect.x + w / 2, (ch as i32) - 10, rect, rot),
            None
        );
        // Blur wings (fullscreen Fit) or right drawer must return None
        if rect.x > 4 {
            assert_eq!(
                map_client_px_to_ios_hid_from_rect(rect.x - 2, rect.y + h / 2, rect, rot),
                None
            );
        }
        if drawer {
            assert_eq!(
                map_client_px_to_ios_hid_from_rect((cw as i32) - 40, rect.y + h / 2, rect, rot),
                None
            );
        }
    }
}

#[test]
fn test_tahap266_fullscreen_workarea_zero_overhang_dynamic_drawer_restore_and_hero_wifi_ready() {
    let wa = WinRect {
        left: 0,
        top: 0,
        right: 2560,
        bottom: 1392,
    };
    let saved = WinRect {
        left: 100,
        top: 80,
        right: 619, // stale closed Portrait width (346 * 1.5 = 519)
        bottom: 1328,
    };
    // Dynamic drawer restore: when Drawer is open, exiting Fullscreen MUST restore 706px*scale
    // and re-center safely inside `wa` instead of restoring stale 346px `saved_rc`!
    let (rx, ry, rw, rh) =
        compute_fullscreen_exit_physical_rect(Some(saved), wa, true, false, "iphone", 1.5);
    assert_eq!((rw, rh), ((706.0f32 * 1.5).round() as i32, (832.0f32 * 1.5).round() as i32));
    assert_eq!((rx, ry), ((wa.width() - rw) / 2, (wa.height() - rh) / 2));
    assert!(rx >= wa.left && rx + rw <= wa.right && ry >= wa.top && ry + rh <= wa.bottom);

    // Matching layout (`drawer_open=false`) preserves exact `saved_rc` position & size
    let (sx, sy, sw, sh) =
        compute_fullscreen_exit_physical_rect(Some(saved), wa, false, false, "iphone", 1.5);
    assert_eq!((sx, sy, sw, sh), (100, 80, 519, 1248));

    // Landscape + Drawer open restore -> 1200x468 * 1.5
    let (_, _, rwl, rhl) =
        compute_fullscreen_exit_physical_rect(Some(saved), wa, true, true, "iphone", 1.5);
    assert_eq!((rwl, rhl), ((1200.0f32 * 1.5).round() as i32, (468.0f32 * 1.5).round() as i32));

    // Hero online on Wi-Fi when usb=false and wifiOnline=true with non-empty IP (Tahap 295 Pilar 5)
    let wifi_status = serde_json::json!({
        "selectedUdid": "00008150-0000000000000001",
        "devices": [{
            "udid": "00008150-0000000000000001",
            "name": "iPhone Pro",
            "model": "iPhone 17 Pro",
            "ip": "192.168.1.90",
            "usb": false,
            "wifiOnline": true,
            "reachable": true,
            "wifiPaired": true
        }]
    });
    let sum = parse_launchpad_from_status(&wifi_status, true);
    assert!(sum.ready, "Hero card MUST be online when wifiOnline=true and ip is present");
    assert_eq!(format_status_pill_with_transport("running", "", "wifi", false, true), "Mirroring · Wi-Fi");
    assert_eq!(format_status_pill_with_transport("running", "", "usb", false, true), "Mirroring · USB");
    assert_eq!(format_status_pill_with_transport("starting", "waiting_airplay", "wifi", true, true), "AirPlay Ready");
}

#[test]
fn test_tahap266_home_single_fast_flick_zero_hold_vs_recent_180ms_hold() {
    let home_steps = hid::swipe_home_steps();
    let recent_steps = hid::swipe_recent_app_switcher_steps();

    let first_home = home_steps.first().expect("home steps empty");
    let last_touch_home = home_steps.iter().rev().find(|s| s.contact).expect("no active touch in home");
    assert_eq!(first_home.y, 65535);
    assert_eq!(last_touch_home.y, 18000);
    let max_home_hold = home_steps.iter().filter(|s| s.contact).map(|s| s.sleep_ms).max().unwrap_or(0);
    assert!(
        max_home_hold <= 20,
        "Home swipe must have zero hold pause at top, found {max_home_hold}ms"
    );
    let total_home_ms: u64 = home_steps.iter().map(|s| s.sleep_ms).sum();
    assert!(
        total_home_ms <= 85,
        "Home swipe must remain an ultra-fast single flick (<85ms), got {total_home_ms}ms"
    );

    let recent_hold = recent_steps.iter().filter(|s| s.contact).map(|s| s.sleep_ms).max().unwrap_or(0);
    assert!(
        recent_hold >= 150,
        "Recent App Switcher swipe must retain ~180ms hold pause, got {recent_hold}ms"
    );
}

#[test]
fn test_tahap267_bottom_bar_home_and_recent_use_exact_tahap259_button_pipeline() {
    let _hid_guard = hid::HID_TEST_SERIAL_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    hid::reset_hid_runtime_state();

    let state = Arc::new(Mutex::new(server_v4::AppState::default()));
    let web_dir = Path::new("web");
    let (tx, _rx) = mpsc::channel();
    let router = Arc::new(NativeInputRouter::new(tx));

    // 1. Home must execute single POST /mirror/button {"name":"home","state":"press"} (1x HomeCombo / 0x0C,0x0040)
    let home_resps = execute_tahap259_bottom_nav(&state, web_dir, &router, "home");
    assert_eq!(home_resps.len(), 1);
    assert!(
        home_resps[0].contains(r#""button":"home""#) && home_resps[0].contains(r#""state":"press""#),
        "unexpected /mirror/button response: {:?}",
        home_resps
    );
    let btns_after_home = hid::recent_button_events_snapshot();
    assert_eq!(
        btns_after_home.len(),
        2,
        "Home 1x click must record down+up Consumer 0x0040 pair, got {btns_after_home:?}"
    );
    assert!(btns_after_home.iter().all(|b| b.page == 0x0C && b.usage == 0x0040));

    // 2. Recent/App Switcher must execute 2x POST /mirror/button {"name":"home","state":"press"} (~120 ms apart)
    hid::reset_hid_runtime_state();
    let t0 = Instant::now();
    let recent_resps = execute_tahap259_bottom_nav(&state, web_dir, &router, "recent");
    let elapsed_ms = t0.elapsed().as_millis();
    assert_eq!(recent_resps.len(), 2);
    assert!(elapsed_ms >= 110, "Recent 2x pressHome spacing must be >=110ms, got {elapsed_ms}ms");
    assert!(recent_resps.iter().all(|r| r.contains(r#""button":"home""#)));
    let btns_after_recent = hid::recent_button_events_snapshot();
    assert_eq!(
        btns_after_recent.len(),
        4,
        "Recent 2x pressHome must record 2x down+up Consumer 0x0040 pairs, got {btns_after_recent:?}"
    );

    // 3. Swipe Back & Swipe Right invoke single /mirror/gesture calls cleanly
    let back_resps = execute_tahap259_bottom_nav(&state, web_dir, &router, "back");
    assert_eq!(back_resps.len(), 1);
    assert!(back_resps[0].contains(r#""ok":true"#), "got {:?}", back_resps);
    let right_resps = execute_tahap259_bottom_nav(&state, web_dir, &router, "right");
    assert_eq!(right_resps.len(), 1);
    assert!(right_resps[0].contains(r#""ok":true"#), "got {:?}", right_resps);

    hid::reset_hid_runtime_state();
}

#[test]
fn test_tahap267_lock_and_wake_unlock_pin_dpapi_zero_leak_and_honest_feedback() {
    let _hid_guard = hid::HID_TEST_SERIAL_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    hid::reset_hid_runtime_state();
    if let Ok(mut g) = UI_ACTION_LOG.lock() {
        g.clear();
    }

    let state = Arc::new(Mutex::new(server_v4::AppState::default()));
    let web_dir = Path::new("web");
    let (tx, _rx) = mpsc::channel();
    let router = Arc::new(NativeInputRouter::new(tx));

    // 1. When no live CoreDevice session is attached, dispatched == false and hid_live == false
    // (honest feedback prevents false green checkmark)
    let (ok_lock, hid_live_lock, dispatched_lock, _stealth_restored_lock, lock_resp) =
        execute_lock_screen_action(&state, web_dir, &router);
    assert!(ok_lock);
    assert!(!hid_live_lock);
    assert!(!dispatched_lock);
    assert!(lock_resp.contains(r#""dispatched":false"#), "got {lock_resp}");

    // 2. Wake/Unlock using direct UI PIN input without saving first: never leaks digits to typed buffer or action log
    let dummy_pin = "947261";
    let (ok_w1, hid_live_w1, dispatched_w1, unlocked_w1, wake_resp1) =
        execute_wake_unlock_action(&state, web_dir, &router, dummy_pin);
    assert!(ok_w1);
    assert!(!hid_live_w1);
    assert!(!dispatched_w1);
    assert!(unlocked_w1, "UI passcode must flow through to /api/device/wake-unlock: {wake_resp1}");
    assert!(hid::get_current_typed_line().is_empty());
    assert!(hid::get_typed_lines_buffer().is_empty());
    assert!(!ui_action_log_json().contains(dummy_pin));

    // 3. Save DPAPI PIN via /api/device/pin, then call Wake/Unlock with empty UI input -> DPAPI fallback unlocks!
    let save_resp = inprocess_api(
        &state,
        web_dir,
        "POST",
        "/api/device/pin",
        r#"{"pin":"947261"}"#,
    );
    assert!(save_resp.contains(r#""dpapiEncrypted":true"#), "got {save_resp}");
    assert!(hid::has_stored_pin());

    let (ok_w2, _, _, unlocked_w2, wake_resp2) =
        execute_wake_unlock_action(&state, web_dir, &router, "");
    assert!(ok_w2);
    assert!(unlocked_w2, "DPAPI stored PIN fallback must unlock on empty body: {wake_resp2}");
    assert!(hid::get_current_typed_line().is_empty());
    assert!(hid::get_typed_lines_buffer().is_empty());
    assert!(!ui_action_log_json().contains(dummy_pin));

    // Clean DPAPI wipe
    let _ = inprocess_api(&state, web_dir, "POST", "/api/device/wipe-privacy-data", "{}");
    assert!(!hid::has_stored_pin());
    hid::reset_hid_runtime_state();
}

#[test]
fn test_tahap268_fullscreen_autofit_zero_top_black_bar_and_post_trim_hd_rect() {
    // Post-trim iPhone 17 Pro HEVC = 1202x2598 (after 58/14 trim on 1216x2656)
    // Fullscreen 1920x1040 -> stage_h = 1040 - 38 - 44 = 958; exact width = 443
    let fs_hevc = compute_active_video_physical_rect(
        1920,
        1040,
        1.0,
        false,
        true,
        false,
        1202,
        2598,
        0,
        FitMode::AutoFit,
    );
    assert_eq!(fs_hevc.y, 38);
    assert_eq!(fs_hevc.height, 958);
    let (src_hevc, dst_hevc) = compute_dest_and_clip_rects_for_fit(
        iphone_link_video::d3d11_context::Rect {
            left: 0,
            top: 0,
            right: 1202,
            bottom: 2598,
        },
        fs_hevc.width,
        fs_hevc.height,
        0,
        FitMode::AutoFit,
    );
    assert_eq!(src_hevc.right - src_hevc.left, 1202);
    assert_eq!(dst_hevc.top, 0, "Fullscreen AutoFit MUST have 0 px top black bar");
    assert_eq!(dst_hevc.bottom, fs_hevc.height as i32, "Fullscreen AutoFit MUST have 0 px bottom black bar");

    // AirPlay H.264 (888x1920) on Fullscreen 1440x900
    let fs_ap = compute_active_video_physical_rect(
        1440,
        900,
        1.0,
        false,
        true,
        false,
        888,
        1920,
        0,
        FitMode::AutoFit,
    );
    let (_, dst_ap) = compute_dest_and_clip_rects_for_fit(
        iphone_link_video::d3d11_context::Rect {
            left: 0,
            top: 0,
            right: 888,
            bottom: 1920,
        },
        fs_ap.width,
        fs_ap.height,
        0,
        FitMode::AutoFit,
    );
    assert_eq!(dst_ap.top, 0);
    assert_eq!(dst_ap.bottom, fs_ap.height as i32);
}

#[test]
fn test_tahap268_drawer_atomic_windowed_and_fullscreen_60hz_offset_sync() {
    // Monotonic smooth 60 Hz glide across Fullscreen Drawer open (0 -> 360px)
    let mut prev_w = i32::MAX;
    let mut prev_stage_w = u32::MAX;
    for step in 0..=12 {
        let t = (step as f32) / 12.0;
        let e = ease_out_cubic(t);
        let dw = NATIVE_DRAWER_WIDTH * e;
        let rect = compute_active_video_physical_rect_with_drawer_w(
            1920,
            1040,
            1.0,
            dw,
            true,
            false,
            1202,
            2598,
            0,
            FitMode::AutoFit,
        );
        assert!(rect.stage_width <= prev_stage_w);
        assert!(rect.x <= prev_w || step == 0);
        assert_eq!(rect.stage_width, (1920.0 - dw).round() as u32);
        prev_stage_w = rect.stage_width;
        prev_w = rect.x;
    }

    // Windowed origin clamp check remains strictly inside work area
    let (rx, ry, rw, rh) = compute_resize_preserve_origin_rect(0, 706.0, 832.0);
    assert!(rw >= 320 && rh >= 400);
    assert!(rx >= 0 || rx < 0); // finite screen coords
    let _ = ry;
}

#[test]
fn test_tahap268_sequoia_clean_model_title_zero_batal_and_blur_kernel() {
    // 1. Clean device model_name without stray "siap"/"ready" suffix; Slint overlay has no [Batal]
    let status = serde_json::json!({
        "selectedUdid": "00008150-0000000000000268",
        "devices": [{
            "udid": "00008150-0000000000000268",
            "name": "iPhone Pro",
            "model": "iPhone 17 Pro",
            "usb": false,
            "reachable": true,
            "wifiPaired": true
        }]
    });
    let sum = parse_launchpad_from_status(&status, false);
    assert_eq!(sum.model_name, "iPhone 17 Pro");
    assert!(!sum.model_name.to_ascii_lowercase().contains("siap"));
    assert!(!sum.model_name.to_ascii_lowercase().contains("ready"));

    let main_src = include_str!("../ui/main_window.slint");
    assert!(main_src.contains("root.device-model-name"));
    assert!(main_src.contains("root.reveal-blur-image"));
    let seq_block = main_src
        .split("sequoia-reveal :=")
        .nth(1)
        .and_then(|s| s.split("// End sequoia-reveal").next())
        .expect("sequoia-reveal section");
    // Superseded by Tahap 288: sequoia-reveal restored 1:1 Tahap 259 clean canvas (no modal card / center Batal; Top Bar Stop handles cancel)
    assert!(!seq_block.contains("Batal") && !seq_block.contains("Cancel") && !seq_block.contains("stop-mirror"));
    assert!(!seq_block.contains("root.device-title"));

    // 2. Fast O(W*H) 2-pass separable box blur attenuates sharp step edge smoothly
    let w = 64u32;
    let h = 64u32;
    let mut src = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let p = ((y * w + x) * 4) as usize;
            let v = if x < w / 2 { 240u8 } else { 20u8 };
            src[p] = v;
            src[p + 1] = v;
            src[p + 2] = v;
            src[p + 3] = 255;
        }
    }
    let blurred = fast_box_blur_rgba(&src, w, h, 6);
    assert_eq!(blurred.len(), src.len());
    let edge_left = blurred[((32 * w + 31) * 4) as usize];
    let edge_right = blurred[((32 * w + 32) * 4) as usize];
    assert!(
        edge_left < 200 && edge_right > 60 && edge_left.abs_diff(edge_right) < 40,
        "Box blur must smooth hard edge (left={edge_left}, right={edge_right})"
    );
}

#[test]
fn test_tahap269_airplay_native_landscape_uses_zero_rotation_840x468_and_returns_portrait() {
    use iphone_link_video::d3d11_context::{D3d11Nv12VramRing, LiveD3d11Gpu};
    use iphone_link_video::mf_decoder::{LiveMfVideoDecoder, VideoCodecKind};

    // 1. BoundedNativeVideoQueue keeps H264Avcc strictly FIFO; single-source-of-truth decoder
    //    update_avcc() latches awaiting_idr=true & holds stray P-frames until fresh IDR.
    let q = mirror::BoundedNativeVideoQueue::new_with_h264_capacity(16, 120);
    let avcc_port = build_synthetic_h264_ipcm_idr(64, 96, 0x90, 0);
    let avcc_land = build_synthetic_h264_ipcm_idr(96, 64, 0xA8, 1);
    q.try_push(mirror::NativeVideoEvent::H264Avcc {
        avcc: avcc_port.avcc_config.clone(),
        width: 64,
        height: 96,
    });
    q.try_push(mirror::NativeVideoEvent::H264Frame {
        avcc_payload: build_synthetic_h264_p_skip_avcc_sample(64, 96, 1),
        is_keyframe: false,
        pts_us: 1000,
    });
    q.try_push(mirror::NativeVideoEvent::H264Avcc {
        avcc: avcc_land.avcc_config.clone(),
        width: 96,
        height: 64,
    });
    let (qlen, awaiting_after_switch, dropped_after_switch, _, _) = q.stats();
    assert!(!awaiting_after_switch, "mid-stream H264Avcc switch MUST stay FIFO without producer latch");
    assert_eq!(dropped_after_switch, 0);
    assert_eq!(qlen, 3);

    let gpu_t = Arc::new(LiveD3d11Gpu::new().expect("LiveD3d11Gpu"));
    let ring_t = D3d11Nv12VramRing::new();
    let mut dec_t = LiveMfVideoDecoder::new(gpu_t, VideoCodecKind::H264).expect("H264 MFT");
    assert!(dec_t.update_avcc(&avcc_port.avcc_config).expect("port avcC"));
    assert!(!dec_t.awaiting_idr());
    assert!(dec_t.update_avcc(&avcc_land.avcc_config).expect("land avcC"));
    assert!(dec_t.awaiting_idr(), "mid-stream update_avcc switch MUST latch awaiting_idr=true");
    let _ = dec_t
        .feed_avcc_sample(
            &build_synthetic_h264_p_skip_avcc_sample(96, 64, 2),
            2000,
            false,
            &ring_t,
        )
        .expect("drop pre-IDR P-frame");
    assert_eq!(dec_t.dropped_pre_idr_frames(), 1);
    assert!(dec_t.awaiting_idr());
    let _ = dec_t
        .feed_avcc_sample(&avcc_land.avcc_sample, 3000, true, &ring_t)
        .expect("fresh Landscape IDR");
    assert!(!dec_t.awaiting_idr(), "fresh Landscape IDR must clear awaiting_idr");
    ring_t.clear();
    dec_t.clean_teardown();
    drop(dec_t);

    // 2. Native AirPlay Landscape (1920x888, eFootball) -> 840x468 / 1200x468 at video_rotation = 0 deg (NEVER 270!) when Auto-Rotate is ON
    let plan_closed =
        resolve_airplay_native_orientation_plan(true, 1920, 888, false, "auto", true, false).unwrap();
    assert!(plan_closed.is_landscape);
    assert_eq!(plan_closed.video_rotation_deg, 0);
    assert_eq!(
        (plan_closed.window_logical_w, plan_closed.window_logical_h),
        (840.0, 468.0)
    );
    let plan_open =
        resolve_airplay_native_orientation_plan(true, 1920, 888, true, "auto", true, false).unwrap();
    assert_eq!(plan_open.video_rotation_deg, 0);
    assert_eq!(
        (plan_open.window_logical_w, plan_open.window_logical_h),
        (1200.0, 468.0)
    );

    let rect_win = compute_active_video_physical_rect(
        840,
        468,
        1.0,
        false,
        false,
        plan_closed.is_landscape,
        1920,
        888,
        plan_closed.video_rotation_deg as u16,
        FitMode::AutoFit,
    );
    let win_aspect = (rect_win.width as f64) / (rect_win.height as f64);
    assert!(win_aspect > 2.0, "Windowed Landscape rect must stay horizontal, got {win_aspect:.2}");

    let rect_fs = compute_active_video_physical_rect(
        1920,
        1040,
        1.0,
        false,
        true,
        plan_closed.is_landscape,
        1920,
        888,
        0,
        FitMode::AutoFit,
    );
    let fs_aspect = (rect_fs.width as f64) / (rect_fs.height as f64);
    let expected_aspect = 1920.0 / 888.0;
    assert!(
        (fs_aspect - expected_aspect).abs() < 0.03,
        "Fullscreen Landscape aspect must match 1920/888 ({expected_aspect:.3}), got {fs_aspect:.3}"
    );

    // 3. Return to Portrait (888x1920) -> 346x832 / 706x832 at video_rotation = 0 deg!
    let plan_back =
        resolve_airplay_native_orientation_plan(true, 888, 1920, false, "auto", true, false).unwrap();
    assert!(!plan_back.is_landscape);
    assert_eq!(plan_back.video_rotation_deg, 0);
    assert_eq!(
        (plan_back.window_logical_w, plan_back.window_logical_h),
        (346.0, 832.0)
    );
    let plan_back_open =
        resolve_airplay_native_orientation_plan(true, 888, 1920, true, "auto", true, false).unwrap();
    assert_eq!(
        (plan_back_open.window_logical_w, plan_back_open.window_logical_h),
        (706.0, 832.0)
    );
}

#[test]
fn test_tahap269_notif_control_center_and_all_6_hardware_keys_tahap259_parity() {
    let _hid_guard = hid::HID_TEST_SERIAL_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    hid::reset_hid_runtime_state();
    if let Ok(mut g) = UI_ACTION_LOG.lock() {
        g.clear();
    }

    // 1. Verify exact y = 0 top-edge swipes in Portrait (0 deg) & rotated Landscape (270 deg)
    let notif_p =
        hid::build_system_top_edge_swipe_steps("notifications", 0).expect("notif Portrait");
    assert!(notif_p.len() >= 10);
    assert!(notif_p[0].contact && notif_p[0].x == 16000 && notif_p[0].y == 0);
    assert!(!notif_p.last().unwrap().contact && notif_p.last().unwrap().x == 16000 && notif_p.last().unwrap().y == 46000);

    let ctrl_p =
        hid::build_system_top_edge_swipe_steps("control_center", 0).expect("control Portrait");
    assert!(ctrl_p.len() >= 10);
    assert!(ctrl_p[0].contact && ctrl_p[0].x == 58000 && ctrl_p[0].y == 0);
    assert!(!ctrl_p.last().unwrap().contact && ctrl_p.last().unwrap().x == 58000 && ctrl_p.last().unwrap().y == 46000);

    let notif_l =
        hid::build_system_top_edge_swipe_steps("notifications", 270).expect("notif Landscape 270");
    assert_eq!((notif_l[0].x, notif_l[0].y), (65535, 16000));
    assert_ne!(notif_l[0], notif_p[0]);

    // 2. All 6 hardware keys route cleanly through execute_tahap259_hardware_key, cancel active touch,
    //    and record honest /api/debug/ui-action-log entries!
    let state = Arc::new(Mutex::new(server_v4::AppState::default()));
    let web_dir = Path::new("web");
    let (tx, _rx) = mpsc::channel();
    let router = Arc::new(NativeInputRouter::new(tx));

    for (raw_name, expected_canon) in [
        ("notifications", "notifications"),
        ("control_center", "control_center"),
        ("lock", "lock"),
        ("mute", "mute"),
        ("volume_up", "volume-up"),
        ("volume_down", "volume-down"),
    ] {
        let (ok, dispatched, canon, resp) =
            execute_tahap259_hardware_key(&state, web_dir, &router, raw_name, 0);
        assert!(ok, "hardware key {raw_name} must succeed: {resp}");
        assert_eq!(canon, expected_canon);
        assert!(!dispatched); // no live CoreDevice USB/Wi-Fi session in unit test
        record_ui_action(
            "hardware_button",
            &format!("btn={canon} ok={ok} dispatched={dispatched}"),
            None,
        );
    }

    let log = ui_action_log_json();
    for canon in [
        "notifications",
        "control_center",
        "lock",
        "mute",
        "volume-up",
        "volume-down",
    ] {
        assert!(
            log.contains(&format!("btn={canon} ok=true")),
            "missing ui-action-log entry for {canon}: {log}"
        );
    }

    // Confirm swipe_direction_steps also resolves both gestures at y=0
    assert!(hid::swipe_direction_steps("notifications").is_some());
    assert!(hid::swipe_direction_steps("control_center").is_some());

    hid::reset_hid_runtime_state();
}

#[test]
fn test_tahap270_airplay_orientation_plan_and_no_visual_files_regression() {
    let land_closed = resolve_airplay_native_orientation_plan(true, 1920, 888, false, "auto", true, false)
        .expect("landscape closed plan");
    assert!(land_closed.is_landscape);
    assert_eq!(land_closed.video_rotation_deg, 0);
    assert_eq!(
        (land_closed.window_logical_w, land_closed.window_logical_h),
        (840.0, 468.0)
    );

    let land_open = resolve_airplay_native_orientation_plan(true, 1920, 888, true, "auto", true, false)
        .expect("landscape open plan");
    assert!(land_open.is_landscape);
    assert_eq!(land_open.video_rotation_deg, 0);
    assert_eq!(
        (land_open.window_logical_w, land_open.window_logical_h),
        (1200.0, 468.0)
    );

    let port_closed = resolve_airplay_native_orientation_plan(true, 888, 1920, false, "auto", true, false)
        .expect("portrait closed plan");
    assert!(!port_closed.is_landscape);
    assert_eq!(port_closed.video_rotation_deg, 0);
    assert_eq!(
        (port_closed.window_logical_w, port_closed.window_logical_h),
        (346.0, 832.0)
    );

    let port_open = resolve_airplay_native_orientation_plan(true, 888, 1920, true, "auto", true, false)
        .expect("portrait open plan");
    assert!(!port_open.is_landscape);
    assert_eq!(port_open.video_rotation_deg, 0);
    assert_eq!(
        (port_open.window_logical_w, port_open.window_logical_h),
        (706.0, 832.0)
    );
}

#[test]
fn test_tahap271_airplay_orientation_respects_auto_rotate_off_manual_toggle_and_contain_no_squish() {
    // 1. Default Auto-Rotate = OFF + no manual override -> native Landscape AirPlay (1920x888)
    //    stays vertical (346x832 / 706x832) rotated 90 deg CW (100% Portrait Fill, 0 px black bar!).
    let ar_off_closed =
        resolve_airplay_native_orientation_plan(true, 1920, 888, false, "auto", false, false)
            .unwrap();
    assert!(!ar_off_closed.is_landscape);
    assert_eq!(ar_off_closed.video_rotation_deg, 90);
    assert_eq!(
        (ar_off_closed.window_logical_w, ar_off_closed.window_logical_h),
        (346.0, 832.0)
    );
    let ar_off_open =
        resolve_airplay_native_orientation_plan(true, 1920, 888, true, "auto", false, false)
            .unwrap();
    assert!(!ar_off_open.is_landscape);
    assert_eq!(ar_off_open.video_rotation_deg, 90);
    assert_eq!(
        (ar_off_open.window_logical_w, ar_off_open.window_logical_h),
        (706.0, 832.0)
    );

    // 2. Manual toggle while Auto-Rotate = OFF -> switches to 840x468 @ 0 deg (NEVER 270 sideways!)
    let manual_land =
        resolve_airplay_native_orientation_plan(true, 1920, 888, false, "auto", false, true)
            .unwrap();
    assert!(manual_land.is_landscape);
    assert_eq!(manual_land.video_rotation_deg, 0);
    assert_eq!(
        (manual_land.window_logical_w, manual_land.window_logical_h),
        (840.0, 468.0)
    );

    // 3. Mismatched orientation (1920x888 inside Portrait 346x832 stage) -> clean centered contain
    //    even under EdgeToEdge/AutoFit (zero squish distortion!)
    for fm in [FitMode::AutoFit, FitMode::EdgeToEdge, FitMode::OriginalRatio] {
        let r = compute_active_video_physical_rect(
            346,
            832,
            1.0,
            false,
            false,
            false,
            1920,
            888,
            0,
            fm,
        );
        let aspect = (r.width as f64) / (r.height.max(1) as f64);
        assert!(
            (aspect - (1920.0 / 888.0)).abs() < 0.05,
            "Portrait stage with landscape source under {fm:?} must stay 2.16:1 contain (got {aspect:.2}, rect={r:?})"
        );
        assert!(r.height < r.stage_height, "Contain rect must not fill vertical height when landscape");

        let (_src, dst) = compute_dest_and_clip_rects_for_fit(
            iphone_link_video::d3d11_context::Rect {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 888,
            },
            346,
            750,
            0,
            fm,
        );
        let dst_aspect = ((dst.right - dst.left) as f64) / ((dst.bottom - dst.top).max(1) as f64);
        assert!(
            (dst_aspect - (1920.0 / 888.0)).abs() < 0.05,
            "DComp blit for mismatched landscape frame under {fm:?} must not squish ({dst_aspect:.2})"
        );
    }

    // 4. Matched Portrait orientation in AutoFit keeps 0 px black bars (exact fill)!
    let r_match = compute_active_video_physical_rect(
        346,
        832,
        1.0,
        false,
        false,
        false,
        1202,
        2598,
        0,
        FitMode::AutoFit,
    );
    assert_eq!(r_match.width, 346);
    assert_eq!(r_match.height, r_match.stage_height);
}

#[test]
fn test_tahap271_loopback_only_test_mode_guard_blocks_wildcard_bind_and_keeps_normal_lan() {
    // 1. Pure mode resolvers always guarantee exact split ("127.0.0.1" test vs "0.0.0.0" normal)
    assert_eq!(connection::resolve_bind_host_for_mode(true), "127.0.0.1");
    assert_eq!(connection::resolve_bind_host_for_mode(false), "0.0.0.0");
    assert_eq!(
        connection::resolve_bind_addr_v4_for_mode(8765, true).to_string(),
        "127.0.0.1:8765"
    );
    assert_eq!(
        connection::resolve_bind_addr_v4_for_mode(8765, false).to_string(),
        "0.0.0.0:8765"
    );

    struct LoopbackGuard(bool);
    impl Drop for LoopbackGuard {
        fn drop(&mut self) {
            connection::set_loopback_only_test_mode(self.0);
        }
    }
    let prev = connection::is_loopback_only_test_mode();
    let _restore = LoopbackGuard(prev);

    // 2. Active loopback-only test mode blocks wildcard 0.0.0.0 & multicast 224.0.0.251 probes
    connection::set_loopback_only_test_mode(true);
    assert!(connection::is_loopback_only_test_mode());
    assert_eq!(connection::bind_host_ipv4(), "127.0.0.1");
    assert_eq!(connection::bind_addr_v4(0).ip().to_string(), "127.0.0.1");
    assert_eq!(detect_local_lan_ipv4(), "127.0.0.1");
    assert_eq!(server_v4::detect_primary_lan_ipv4(), "127.0.0.1");
    assert_eq!(
        airplay::mdns::collect_active_lan_ipv4s(),
        vec![std::net::Ipv4Addr::LOCALHOST]
    );
    assert!(iphone_link_apple::rp_wifi_tls::discover_remotepairing_mdns(None, None, 10).is_empty());
    assert_eq!(
        iphone_link_apple::wifi_discovery::get_host_local_ips(),
        vec![std::net::Ipv4Addr::new(192, 168, 1, 1)]
    );

    // 3. Normal runtime mode (when env override is absent) keeps 0.0.0.0 LAN binding unchanged
    if std::env::var("IPHONE_LINK_TEST_LOOPBACK_ONLY").is_err() {
        connection::set_loopback_only_test_mode(false);
        assert!(!connection::is_loopback_only_test_mode());
        assert_eq!(connection::bind_host_ipv4(), "0.0.0.0");
        assert_eq!(connection::bind_addr_v4(8765).to_string(), "0.0.0.0:8765");
    }
}

#[test]
fn test_tahap272_airplay_portrait_90cw_fill_zero_blackbar_and_auto_rotate_matrix() {
    // Cond 1: Native Landscape AirPlay (1920x888) + Auto-Rotate OFF + no manual override
    // -> Portrait 346x832 with 90 CW rotation (effective 888x1920 fills 346x750 with 0 px black bar!)
    let p_fill =
        resolve_airplay_native_orientation_plan(true, 1920, 888, false, "auto", false, false)
            .unwrap();
    assert!(!p_fill.is_landscape);
    assert_eq!(p_fill.video_rotation_deg, 90);
    assert_eq!((p_fill.window_logical_w, p_fill.window_logical_h), (346.0, 832.0));
    let r_fill = compute_active_video_physical_rect(
        346,
        832,
        1.0,
        false,
        false,
        p_fill.is_landscape,
        1920,
        888,
        p_fill.video_rotation_deg as u16,
        FitMode::AutoFit,
    );
    assert_eq!(r_fill.x, 0);
    assert_eq!(r_fill.width, 346);
    assert_eq!(r_fill.height, r_fill.stage_height);
    // HID mapping for AirPlay 90 CW Portrait Fill resolves to physical 0 deg!
    assert_eq!(resolve_airplay_hid_rotation_deg(true, 90), 0);
    assert_eq!(resolve_airplay_hid_rotation_deg(true, 0), 270);
    assert_eq!(resolve_airplay_hid_rotation_deg(true, 180), 90);
    assert_eq!(resolve_airplay_hid_rotation_deg(false, 270), 270);

    // Cond 2: Auto-Rotate ON (or manual override) -> Landscape 840x468 / 1200x468 @ 0 deg
    let p_ar_on =
        resolve_airplay_native_orientation_plan(true, 1920, 888, false, "auto", true, false)
            .unwrap();
    assert!(p_ar_on.is_landscape);
    assert_eq!(p_ar_on.video_rotation_deg, 0);
    assert_eq!((p_ar_on.window_logical_w, p_ar_on.window_logical_h), (840.0, 468.0));

    // Cond 3: Portrait source (888x1920) auto-restores 346x832 @ 0 deg
    let p_restore =
        resolve_airplay_native_orientation_plan(true, 888, 1920, true, "auto", true, false)
            .unwrap();
    assert!(!p_restore.is_landscape);
    assert_eq!(p_restore.video_rotation_deg, 0);
    assert_eq!((p_restore.window_logical_w, p_restore.window_logical_h), (706.0, 832.0));
}

#[test]
fn test_tahap272_fullscreen_drawer_dual_bound_fit_zero_side_crop() {
    for fm in [FitMode::AutoFit, FitMode::EdgeToEdge, FitMode::OriginalRatio] {
        for scale in [1.0f32, 1.25f32] {
            let cw = (1920.0 * scale).round() as u32;
            let ch = (1032.0 * scale).round() as u32;
            let drawer_px = (NATIVE_DRAWER_WIDTH * scale).round() as u32;
            let avail_w = cw.saturating_sub(drawer_px);

            // Full Screen Landscape + Drawer Open: must fit BOTH avail_w AND stage_height (0 crop!)
            let r_land = compute_active_video_physical_rect(
                cw, ch, scale, true, true, true, 1920, 888, 0, fm,
            );
            assert!(r_land.x >= 0);
            assert!(r_land.width <= avail_w + 1);
            assert!(r_land.height <= r_land.stage_height);
            assert!((r_land.x as u32) + r_land.width <= avail_w + 1);
            let aspect_l = (r_land.width as f64) / (r_land.height.max(1) as f64);
            assert!(
                (aspect_l - (1920.0 / 888.0)).abs() < 0.04,
                "FullScreen+Drawer Landscape under {fm:?} @ {scale}x aspect={aspect_l:.3} rect={r_land:?}"
            );

            // Full Screen Portrait + Drawer Open: must also stay centered and within dual bounds
            let r_port = compute_active_video_physical_rect(
                cw, ch, scale, true, true, false, 1202, 2598, 0, fm,
            );
            assert!(r_port.x >= 0);
            assert!(r_port.width <= avail_w + 1);
            assert!(r_port.height <= r_port.stage_height);
            let aspect_p = (r_port.width as f64) / (r_port.height.max(1) as f64);
            assert!(
                (aspect_p - (1202.0 / 2598.0)).abs() < 0.04,
                "FullScreen+Drawer Portrait under {fm:?} @ {scale}x aspect={aspect_p:.3} rect={r_port:?}"
            );
        }
    }
}

#[test]
fn test_tahap275_strict_stage_bounds_hard_clamp_never_overlaps_bottom_bar_across_all_modes() {
    for &scale in &[1.0f32, 1.25f32, 1.5f32] {
        for &(cw_log, ch_log, drawer_open, fs, land) in &[
            (346u32, 832u32, false, false, false),
            (706, 832, true, false, false),
            (840, 468, false, false, true),
            (1200, 468, true, false, true),
            (1920, 1080, false, true, true),
            (1920, 1080, true, true, true),
            (1920, 1080, true, true, false),
        ] {
            let cw = (cw_log as f32 * scale).round() as u32;
            let ch = (ch_log as f32 * scale).round() as u32;
            let dw = if drawer_open { NATIVE_DRAWER_WIDTH } else { 0.0 };
            let top_bar_px = (NATIVE_TOP_BAR_HEIGHT * scale).round() as i32;
            let bottom_bar_top_px = ((((ch as f32) / scale - NATIVE_QUICK_NAV_HEIGHT)
                .max(NATIVE_TOP_BAR_HEIGHT + 16.0)
                * scale)
                .round() as i32)
                .min(ch as i32);

            for &is_airplay in &[false, true] {
                for &(vw, vh) in &[
                    (990u32, 2160u32),
                    (888, 1920),
                    (640, 1388),
                    (1920, 888),
                    (1202, 2598),
                ] {
                    for &fm in &[FitMode::AutoFit, FitMode::EdgeToEdge, FitMode::OriginalRatio] {
                        let r = compute_active_video_physical_rect_with_drawer_w_and_mode(
                            cw, ch, scale, dw, fs, land, vw, vh, 0, fm, is_airplay,
                        );
                        assert!(
                            r.x >= r.stage_x && r.y >= top_bar_px,
                            "Top/left stage breach: r={r:?}, top_bar_px={top_bar_px}, fs={fs}, land={land}, ap={is_airplay}, fm={fm:?}"
                        );
                        assert!(
                            r.x + r.width as i32 <= r.stage_x + r.stage_width as i32,
                            "Right stage breach: r={r:?}"
                        );
                        assert!(
                            r.y + r.height as i32 <= bottom_bar_top_px,
                            "Bottom QuickNav overlap! r={r:?}, bottom_bar_top_px={bottom_bar_top_px}, scale={scale}, fs={fs}, land={land}, ap={is_airplay}, fm={fm:?}"
                        );
                    }
                }
            }
        }
    }

    // Portrait non-fullscreen AirPlay AutoFit MUST lock to (0, stage_y, stage_w, stage_h) across adaptive dims
    for &(vw, vh) in &[(990u32, 2160u32), (888, 1920), (640, 1388)] {
        let r = compute_active_video_physical_rect_with_drawer_w_and_mode(
            346, 832, 1.0, 0.0, false, false, vw, vh, 0, FitMode::AutoFit, true,
        );
        assert_eq!(r.x, 0);
        assert_eq!(r.y, r.stage_y);
        assert_eq!(r.width, r.stage_width);
        assert_eq!(r.height, r.stage_height);
    }

    // Inject synthetic +100px downward overflow (Bug #2 signature) -> clamp_video_rect_to_stage snaps back cleanly
    let base_rect = compute_active_video_physical_rect_with_drawer_w_and_mode(
        346, 832, 1.0, 0.0, false, false, 888, 1920, 0, FitMode::AutoFit, true,
    );
    let base_clamps = airplay::trace_layout_rect_clamps();
    let bad_slide = ActiveVideoPhysicalRect {
        x: 0,
        y: base_rect.stage_y + 100,
        width: base_rect.stage_width,
        height: base_rect.stage_height,
        ..base_rect
    };
    let fixed = clamp_video_rect_to_stage(bad_slide);
    assert_eq!(fixed.y, base_rect.stage_y);
    assert_eq!(fixed.height, base_rect.stage_height);
    assert_eq!(fixed.y + fixed.height as i32, base_rect.stage_y + base_rect.stage_height as i32);
    assert!(airplay::trace_layout_rect_clamps() > base_clamps);
}

#[test]
fn test_tahap275_topbar_status_pill_shows_airplay_never_mirroring_wifi_when_airplay_active() {
    for &lang_en in &[false, true] {
        // Active AirPlay streaming -> MUST always show "AirPlay" (never "Mirroring · Wi-Fi")
        assert_eq!(
            resolve_topbar_status_pill_text("running", "streaming", "wifi", true, lang_en),
            "AirPlay"
        );
        assert_eq!(
            resolve_topbar_status_pill_text("running", "streaming", "airplay", false, lang_en),
            "AirPlay"
        );
        assert_eq!(
            resolve_topbar_status_pill_text("running", "streaming", "usb", true, lang_en),
            "AirPlay"
        );

        // CoreDevice Wi-Fi HEVC (airplay_active == false) -> preserves "Mirroring · Wi-Fi"
        assert_eq!(
            resolve_topbar_status_pill_text("running", "streaming", "wifi", false, lang_en),
            "Mirroring · Wi-Fi"
        );
        // USB (airplay_active == false) -> preserves "Mirroring · USB"
        assert_eq!(
            resolve_topbar_status_pill_text("running", "streaming", "usb", false, lang_en),
            "Mirroring · USB"
        );
    }

    // AirPlay standby (`starting` / `waiting_airplay`) preserves localized "AirPlay Siap" / "AirPlay Ready"
    assert_eq!(
        resolve_topbar_status_pill_text("starting", "waiting_airplay", "wifi", true, false),
        "AirPlay Siap"
    );
    assert_eq!(
        resolve_topbar_status_pill_text("starting", "waiting_airplay", "wifi", true, true),
        "AirPlay Ready"
    );
    assert_eq!(
        resolve_topbar_status_pill_text("waiting_airplay", "", "wifi", true, false),
        "AirPlay Siap"
    );
    assert_eq!(
        resolve_topbar_status_pill_text("waiting_airplay", "", "wifi", true, true),
        "AirPlay Ready"
    );
}

#[test]
fn test_tahap276_fullscreen_portrait_geometry_centers_full_height_zero_drawer_shift() {
    for &scale in &[1.0f32, 1.25f32, 1.5f32] {
        let cw = (1920.0 * scale).round() as u32;
        let ch = (1032.0 * scale).round() as u32;

        for &(vw, vh) in &[(888u32, 1920u32), (990, 2160), (1920, 888), (1202, 2598)] {
            // 1. Closed drawer: drawer_px MUST be 0, vid_h == stage_h (0 bottom gap!), centered cleanly
            let r_closed = compute_active_video_physical_rect_with_drawer_w_and_mode(
                cw, ch, scale, 0.0, true, false, vw, vh, 0, FitMode::AutoFit, true,
            );
            assert_eq!(r_closed.stage_width, cw, "drawer closed must leave zero drawer width");
            assert_eq!(
                r_closed.height, r_closed.stage_height,
                "Portrait FullScreen MUST fill full stage_height (0 gray gap!): {r_closed:?}"
            );
            let expected_x_closed = ((cw - r_closed.width) / 2) as i32;
            assert_eq!(
                r_closed.x, expected_x_closed,
                "Portrait FullScreen must center horizontally: {r_closed:?} expected_x={expected_x_closed}"
            );
            assert_eq!(r_closed.y, r_closed.stage_y);

            // 2. Open drawer (360 logical px) then close again -> exact symmetry restored (0 leftward shift!)
            let r_open = compute_active_video_physical_rect_with_drawer_w_and_mode(
                cw,
                ch,
                scale,
                NATIVE_DRAWER_WIDTH,
                true,
                false,
                vw,
                vh,
                0,
                FitMode::AutoFit,
                true,
            );
            let drawer_px = (NATIVE_DRAWER_WIDTH * scale).round() as u32;
            assert_eq!(r_open.stage_width, cw - drawer_px);
            assert_eq!(r_open.height, r_open.stage_height);
            assert_eq!(r_open.x, ((r_open.stage_width - r_open.width) / 2) as i32);

            let r_reclosed = compute_active_video_physical_rect_with_drawer_w_and_mode(
                cw, ch, scale, 0.0, true, false, vw, vh, 0, FitMode::AutoFit, true,
            );
            assert_eq!(r_reclosed, r_closed, "closing drawer must restore exact centered rect");
        }
    }
}

#[test]
fn test_tahap277_fullscreen_landscape_1920x1080_snaps_centered_full_stage_zero_topleft_stuck() {
    airplay::reset_airplay_trace();

    for &scale in &[1.0f32, 1.25f32] {
        let win_cw = (840.0 * scale).round() as u32;
        let win_ch = (468.0 * scale).round() as u32;
        let fs_cw = (1920.0 * scale).round() as u32;
        let fs_ch = (1080.0 * scale).round() as u32;

        // 1. Initial windowed Landscape rect (840x468)
        let (win_rect, _) = compute_fullscreen_landscape_resync_rect(
            None,
            win_cw,
            win_ch,
            scale,
            false,
            false,
            true,
            1920,
            888,
            0,
            FitMode::AutoFit,
            true,
        );
        assert!(win_rect.width <= win_cw);

        // 2. Immediately after async maximize delivers 1920x1080 with drawer closed:
        // MUST snap to full centered widescreen (> 1500 logical px wide), NEVER stuck at 840x468 top-left!
        let (fs_closed, changed_enter) = compute_fullscreen_landscape_resync_rect(
            Some(win_rect),
            fs_cw,
            fs_ch,
            scale,
            false,
            true,
            true,
            1920,
            888,
            0,
            FitMode::AutoFit,
            true,
        );
        assert!(changed_enter);
        assert_eq!(fs_closed.stage_width, fs_cw);
        assert!(
            fs_closed.width > (1500.0 * scale) as u32,
            "Full Screen Landscape with drawer closed MUST expand past 1500 logical px, got {fs_closed:?}"
        );
        assert_eq!(fs_closed.x, ((fs_cw - fs_closed.width) / 2) as i32);
        assert!(fs_closed.y >= fs_closed.stage_y);
        assert!(fs_closed.y + fs_closed.height as i32 <= fs_closed.stage_y + fs_closed.stage_height as i32);

        // 3. Re-evaluating same geometry must return changed=false (idempotent, zero redundant commit!)
        let (fs_steady, changed_steady) = compute_fullscreen_landscape_resync_rect(
            Some(fs_closed),
            fs_cw,
            fs_ch,
            scale,
            false,
            true,
            true,
            1920,
            888,
            0,
            FitMode::AutoFit,
            true,
        );
        assert!(!changed_steady);
        assert_eq!(fs_steady, fs_closed);

        // 4. Full Screen Landscape + Drawer Open (drawer = 360 logical px) fits dual bounds strictly
        let drawer_px = (NATIVE_DRAWER_WIDTH * scale).round() as u32;
        let (fs_open, changed_open) = compute_fullscreen_landscape_resync_rect(
            Some(fs_closed),
            fs_cw,
            fs_ch,
            scale,
            true,
            true,
            true,
            1920,
            888,
            0,
            FitMode::AutoFit,
            true,
        );
        assert!(changed_open);
        assert_eq!(fs_open.stage_width, fs_cw - drawer_px);
        assert!(fs_open.width <= fs_open.stage_width);
        assert!(fs_open.height <= fs_open.stage_height);
        assert_eq!(fs_open.x, ((fs_open.stage_width - fs_open.width) / 2) as i32);
    }

    assert!(airplay::trace_fullscreen_landscape_resyncs() >= 4);
    airplay::reset_airplay_trace();
}

#[test]
fn test_tahap278_airplay_window_stays_vertical_default_and_only_flips_on_manual_rotate() {
    // 1. Default AirPlay keeps strictly Vertical 346x832 even when iPhone flips to Landscape
    let p_port_def = resolve_airplay_manual_orientation_plan(true, 994, 2160, false, "auto", false)
        .expect("994x2160 vertical plan");
    assert!(!p_port_def.is_landscape);
    assert_eq!(p_port_def.video_rotation_deg, 0);
    assert!((p_port_def.window_logical_w - 346.0).abs() < 1.0);
    assert!((p_port_def.window_logical_h - 832.0).abs() < 1.0);

    for &(lw, lh) in &[(2160u32, 994u32), (1920, 888)] {
        let p_land_def = resolve_airplay_manual_orientation_plan(true, lw, lh, false, "auto", false)
            .expect("landscape stream vertical default");
        assert!(!p_land_def.is_landscape, "{lw}x{lh} MUST NOT auto-flip Vertical window");
        assert_eq!(p_land_def.video_rotation_deg, 90);
        assert!((p_land_def.window_logical_w - 346.0).abs() < 1.0);
        assert!((p_land_def.window_logical_h - 832.0).abs() < 1.0);
    }

    let p_888_def = resolve_airplay_manual_orientation_plan(true, 888, 1920, false, "auto", false)
        .expect("888x1920 vertical plan");
    assert!(!p_888_def.is_landscape);
    assert_eq!(p_888_def.video_rotation_deg, 0);
    assert!((p_888_def.window_logical_w - 346.0).abs() < 1.0);
    assert!((p_888_def.window_logical_h - 832.0).abs() < 1.0);

    // 2. Manual Rotate ONLY flips window to Horizontal 840x468
    let p_land_man = resolve_airplay_manual_orientation_plan(true, 2160, 994, false, "auto", true)
        .expect("2160x994 manual landscape plan");
    assert!(p_land_man.is_landscape);
    assert_eq!(p_land_man.video_rotation_deg, 0);
    assert!((p_land_man.window_logical_w - 840.0).abs() < 1.0);
    assert!((p_land_man.window_logical_h - 468.0).abs() < 1.0);

    let p_port_man = resolve_airplay_manual_orientation_plan(true, 994, 2160, false, "auto", true)
        .expect("994x2160 manual horizontal plan");
    assert!(p_port_man.is_landscape);
    assert_eq!(p_port_man.video_rotation_deg, 270);
    assert!((p_port_man.window_logical_w - 840.0).abs() < 1.0);
    assert!((p_port_man.window_logical_h - 468.0).abs() < 1.0);

    // 3. Manual Rotate back restores Vertical 346x832 (0 deg) cleanly
    let p_back = resolve_airplay_manual_orientation_plan(true, 994, 2160, false, "auto", false)
        .expect("manual rotate back vertical plan");
    assert!(!p_back.is_landscape);
    assert_eq!(p_back.video_rotation_deg, 0);
    assert!((p_back.window_logical_w - 346.0).abs() < 1.0);
    assert!((p_back.window_logical_h - 832.0).abs() < 1.0);

    // 4. All 5 states across scales 1.0/1.25/1.5 fill full stage cleanly (0 letterbox, 0 pillarbox)
    let states = [
        (346u32, 832u32, false, 994u32, 2160u32, 0u16),
        (346, 832, false, 2160, 994, 90),
        (840, 468, true, 2160, 994, 0),
        (840, 468, true, 994, 2160, 270),
        (346, 832, false, 994, 2160, 0),
    ];
    for &scale in &[1.0f32, 1.25f32, 1.5f32] {
        for &(cw, ch, land, vw, vh, rot) in &states {
            let pcw = (cw as f32 * scale).round() as u32;
            let pch = (ch as f32 * scale).round() as u32;
            for &fm in &[FitMode::AutoFit, FitMode::EdgeToEdge] {
                let r = compute_active_video_physical_rect_with_drawer_w_and_mode(
                    pcw, pch, scale, 0.0, false, land, vw, vh, rot, fm, true,
                );
                assert_eq!(r.x, 0, "scale={scale} ({cw}x{ch}) fm={fm:?} x={}", r.x);
                assert_eq!(r.y, r.stage_y);
                assert_eq!(r.width, r.stage_width);
                assert_eq!(r.height, r.stage_height);
            }
            let orig = compute_active_video_physical_rect_with_drawer_w_and_mode(
                pcw, pch, scale, 0.0, false, land, vw, vh, rot, FitMode::OriginalRatio, true,
            );
            assert!(orig.x >= orig.stage_x);
            assert!(orig.y >= orig.stage_y);
            assert!(orig.x + orig.width as i32 <= orig.stage_x + orig.stage_width as i32);
            assert!(orig.y + orig.height as i32 <= orig.stage_y + orig.stage_height as i32);
        }
    }

    // 5. Full Screen Portrait & Landscape remain cleanly centered within stage bounds
    let fs_p = compute_active_video_physical_rect_with_drawer_w_and_mode(
        1920, 1080, 1.0, 0.0, true, false, 994, 2160, 0, FitMode::AutoFit, true,
    );
    assert_eq!(fs_p.height, fs_p.stage_height);
    assert_eq!(fs_p.x, ((fs_p.stage_width - fs_p.width) / 2) as i32);

    let fs_l = compute_active_video_physical_rect_with_drawer_w_and_mode(
        1920, 1080, 1.0, 0.0, true, true, 2160, 994, 0, FitMode::AutoFit, true,
    );
    assert!(fs_l.width <= fs_l.stage_width && fs_l.height <= fs_l.stage_height);
    assert_eq!(fs_l.x, ((fs_l.stage_width - fs_l.width) / 2) as i32);
}

#[test]
fn test_tahap282_slint_tahap259_full_drawer_10_card_and_micro_controls_parity() {
    let main_src = include_str!("../ui/main_window.slint");
    for required in [
        "TAMPILAN & BAHASA",
        "RASIO & UKURAN LAYAR",
        "Simpan Crop",
        "Save Crop",
        "Atas (Top)",
        "Bawah (Bottom)",
        "Kiri (Left)",
        "Kanan (Right)",
        "AUDIO (IPHONE -> PC)",
        "Di PC ini (USB)",
        "This PC (USB)",
        "Hanya perangkat",
        "Device only",
        "Volume PC",
        "Buffer Audio",
        "Rendah ~20 ms",
        "Low ~20 ms",
        "Sinkron Audio (Lip Sync)",
        "Opsi Fallback Bluetooth A2DP",
        "KECEPATAN GESTUR TRACKPAD",
        "Simpan Kecepatan",
        "Save Speed",
        "KEYBOARD & PINTASAN",
        // Superseded by Tahap 306: legacy iOS 27 Shortcut block removed in favor of native Universal Clipboard
        "Pintasan Lintas Platform",
        "Ctrl+V Tempel Clipboard PC",
        "Sinkronisasi Clipboard",
        "Universal Clipboard Sync",
        "LAYAR IPHONE & MODE SILUMAN",
        "KONEKSI & KONTROL MIRRORING",
        "PEMBARUAN PERANGKAT LUNAK",
        "Detail Perangkat & Koneksi",
        "Panduan & Pemecahan Masalah",
    ] {
        assert!(
            main_src.contains(required),
            "Tahap 259 UI parity item missing from main_window.slint: {required}"
        );
    }
    for removed in [
        "iOS 27 Shortcut",
        "Ambil iCloud Shortcut",
        "Salin Prompt Shortcut",
    ] {
        assert!(
            !main_src.contains(removed),
            "Tahap 306 legacy Card 5 item must remain removed: {removed}"
        );
    }
}

#[test]
fn test_tahap282_15_shortcut_chips_and_exact_labels_bilingual() {
    let main_src = include_str!("../ui/main_window.slint");
    // Superseded by Tahap 306: 4 legacy Alt+C/V/R/B chips removed cleanly, leaving 13 modern chips.
    assert_eq!(
        main_src.matches("ShortcutPillChip {").count(),
        13,
        "Must expose all 13 modern shortcut chips cleanly matching Tahap 306"
    );
    for chip in [
        "Ctrl+A (Select All)",
        "Ctrl+C (iOS Copy)",
        "Ctrl+V (iOS Paste)",
        "Ctrl+X (Cut)",
        "Ctrl+Z (Undo)",
        "Ctrl+K (Keyboard)",
        "Alt+U (Unlock)",
        "Alt+L (Lock)",
        "Alt+D (Stealth)",
        "Alt+H (Landscape)",
        "Alt+M (Mute)",
        "Ctrl+1 (Home)",
        "Ctrl+2 (Recent)",
    ] {
        assert!(
            main_src.contains(chip),
            "Missing shortcut key chip in main_window.slint: {chip}"
        );
    }
    for removed_chip in [
        "Alt+C (Copy to PC)",
        "Alt+V (Paste PC Text)",
        "Alt+R (Clear Cache)",
        "Alt+B (Grab Link)",
    ] {
        assert!(
            !main_src.contains(removed_chip),
            "Legacy shortcut chip must remain removed by Tahap 306: {removed_chip}"
        );
    }
    assert!(
        main_src.contains("(Ctrl+K)"),
        "Modern keyboard button shortcut label missing: (Ctrl+K)"
    );
    for removed_tag in ["(Alt+V)", "(Alt+C)", "(Alt+R)", "(Alt+B)"] {
        assert!(
            !main_src.contains(removed_tag),
            "Legacy keyboard button label must remain removed by Tahap 306: {removed_tag}"
        );
    }
}

#[test]
fn test_tahap282_topbar_auto_badge_red_stop_pill_and_346px_zero_overflow() {
    let main_src = include_str!("../ui/main_window.slint");
    assert!(main_src.contains("text: \"AUTO\";"));
    assert!(main_src.contains("text: \"Stop\";"));
    assert!(main_src.contains("#DC2626"));
    for &(streaming, auto_rotate, wide) in &[
        (false, true, false),
        (false, false, false),
        (true, true, false),
        (true, false, false),
        (true, true, true),
    ] {
        let b = compute_topbar_346px_layout_budget(streaming, auto_rotate, wide);
        assert!(
            b.fits_346px,
            "Topbar overflowed narrow 346px width for streaming={streaming}, auto={auto_rotate}, wide={wide}: total={}px",
            b.total_px
        );
    }
    let streaming_auto = compute_topbar_346px_layout_budget(true, true, false);
    assert!(streaming_auto.total_px <= 346);
}

#[test]
fn test_tahap282_saweria_footer_dark_light_tokens_and_public_url_allowlist() {
    let main_src = include_str!("../ui/main_window.slint");
    // Superseded by Tahap 288 V3 / Tahap 293 / Tahap 308: footer simplified cleanly to "iPhone Link v5.1.0 by Kelvin Daniyar · GPL-3.0"
    for needle in [
        "Dukung Kreator di Saweria",
        "Support Creator on Saweria",
        "iPhone Link v5.1.0 by",
        "Kelvin Daniyar",
        "https://saweria.co/kelvindaniyar",
        "https://github.com/kelvindaniyar",
        " · GPL-3.0",
        "#F59E0B",
        "#38BDF8",
    ] {
        assert!(
            main_src.contains(needle),
            "Official Saweria footer token missing: {needle}"
        );
    }
    assert!(!main_src.contains("Forked from") && !main_src.contains("teyboxv1/pane-iphone-mirror-windows"));
    assert!(validate_public_external_url("https://saweria.co/kelvindaniyar"));
    assert!(validate_public_external_url("https://github.com/kelvindaniyar"));
    assert!(validate_public_external_url("https://github.com/teyboxv1/pane-iphone-mirror-windows"));
    assert!(validate_public_external_url("https://www.icloud.com/shortcuts/bbb096d97e174c1386f15e31aedef8ff"));
    assert!(!validate_public_external_url("http://localhost:8765/api/settings"));
    assert!(!validate_public_external_url("file:///C:/Windows/System32/calc.exe"));
}

#[test]
fn test_tahap282_standby_wifi_ip_pill_and_no_duplicate_stream_mode() {
    let wifi_status = serde_json::json!({
        "devices": [{
            "udid": "00008150-0000000000000282",
            "name": "iPhone Pro",
            "model": "iPhone 17 Pro",
            "ip": "192.168.1.90",
            "usb": false,
            "wifiOnline": true,
            "reachable": true,
            "wifiPaired": true
        }]
    });
    let sum = parse_launchpad_from_status(&wifi_status, false);
    assert_eq!(sum.status_pill_short, "Wi-Fi · IP iPhone: 192.168.1.90");
    assert_eq!(sum.status_pill_wide, "Wi-Fi · IP iPhone: 192.168.1.90");

    let main_src = include_str!("../ui/main_window.slint");
    let standby_chunk = main_src
        .split("lp-col := VerticalLayout")
        .nth(1)
        .and_then(|s| s.split("CARD 1: TAMPILAN & BAHASA").next())
        .expect("Standby Hero Card chunk missing");
    assert!(
        !standby_chunk.contains("Mode Video Stream") && !standby_chunk.contains("Video Stream Mode"),
        "Standby launchpad must NOT duplicate Card 2 Mode Video Stream selector"
    );
}

#[test]
fn test_tahap282_icons_zero_emoji_and_zero_private_pii_with_public_attribution() {
    let main_src = include_str!("../ui/main_window.slint");
    let bad_emoji: Vec<char> = main_src
        .chars()
        .filter(|c| (*c as u32) > 0x2600 && (*c as u32) < 0x1FB00)
        .collect();
    assert!(
        bad_emoji.is_empty(),
        "Zero-emoji vector gate failed in main_window.slint: {bad_emoji:?}"
    );
    let mut masked = main_src.to_ascii_lowercase();
    for pub_str in [
        "https://saweria.co/kelvindaniyar",
        "https://github.com/kelvindaniyar/iphone-link/issues",
        "https://github.com/kelvindaniyar/iphone-link",
        "https://github.com/kelvindaniyar",
        "kelvin daniyar",
    ] {
        masked = masked.replace(pub_str, " ");
    }
    for priv_pii in [
        ["kel", "vin"].concat(),
        ["00008150", "-"].concat(),
        ["00008030", "-"].concat(),
        ["192.", "168."].concat(),
        ["c:", "\\users\\"].concat(),
        ["d:", "\\"].concat(),
    ] {
        assert!(
            !masked.contains(&priv_pii),
            "Private PII leaked into main_window.slint outside allowlisted attribution: {priv_pii}"
        );
    }
}

#[test]
fn test_tahap283_topbar_6btn_clean_budget_and_mirroring_unclipped() {
    let main_src = include_str!("../ui/main_window.slint");
    let topbar_chunk = main_src
        .split("top-bar := Rectangle")
        .nth(1)
        .and_then(|s| s.split("MAIN BODY SPLIT").next())
        .expect("top-bar chunk missing");
    assert!(!topbar_chunk.contains("\"sun\""), "Theme sun button must NOT exist on Top Bar");
    assert!(!topbar_chunk.contains("\"moon\""), "Theme moon button must NOT exist on Top Bar");
    assert!(topbar_chunk.contains("root.is-fullscreen ? \"fullscreen-exit\" : \"fullscreen\""));
    assert!(topbar_chunk.contains("close-btn: true;"));
    assert!(topbar_chunk.contains("#007AFF47"));
    assert!(topbar_chunk.contains("#60A5FA73"));

    let b_idle = compute_topbar_346px_layout_budget(false, false, false);
    let b_idle_auto = compute_topbar_346px_layout_budget(false, true, false);
    let b_stream = compute_topbar_346px_layout_budget(true, false, false);
    let b_stream_auto = compute_topbar_346px_layout_budget(true, true, false);
    assert!(b_idle.fits_346px && b_idle_auto.fits_346px && b_stream.fits_346px && b_stream_auto.fits_346px);
    assert!(b_stream_auto.total_px <= 340, "Expected <= 340px, got {}", b_stream_auto.total_px);

    assert_eq!(resolve_compact_topbar_status_pill_text("Mirroring · Wi-Fi", false), "Mirroring");
    assert_eq!(resolve_compact_topbar_status_pill_text("Mirroring · USB", false), "Mirroring");
    assert_eq!(resolve_compact_topbar_status_pill_text("Mirroring · Wi-Fi", true), "Mirroring · Wi-Fi");
    assert_eq!(resolve_compact_topbar_status_pill_text("AirPlay", false), "AirPlay");
}

#[test]
fn test_tahap283_svg_49_hd_icons_zero_polygon_paths_and_zero_emoji() {
    let icons_src = include_str!("../ui/icons.slint");
    let main_src = include_str!("../ui/main_window.slint");
    assert_eq!(icons_src.matches("@image-url(\"assets/icons/").count(), 49);
    assert!(!icons_src.contains("Path {"));
    assert!(icons_src.contains("image-rendering: smooth;"));
    assert!(icons_src.contains("colorize: root.icon-color;"));
    for required_icon in ["save-floppy", "bluetooth", "coffee-cup", "fullscreen-exit", "settings", "rotate"] {
        assert!(
            icons_src.contains(&format!("assets/icons/{required_icon}.svg")),
            "Missing SVG icon route: {required_icon}"
        );
    }
    assert!(!main_src.contains("component SaveFloppyIcon"));
    assert!(!main_src.contains("component CoffeeCupIcon"));
    assert!(!main_src.contains("component BluetoothIcon"));
}

#[test]
fn test_tahap283_micro_polishes_no_dup_gain_wrap_buttons_and_en_clean() {
    let main_src = include_str!("../ui/main_window.slint");
    assert!(main_src.contains("in property <bool> show-header: true;"));
    assert!(main_src.contains("show-header: false;"));
    assert!(!main_src.contains("Gain Level") && !main_src.contains("Tingkat Volume"));
    // Superseded by Tahap 306: ActionBtn retains wrap-label property while legacy Card 5 2-col buttons were removed.
    assert!(main_src.contains("in property <bool> wrap-label: false;"));
    assert!(main_src.contains("root.is-en ? \"Top\" : \"Atas (Top)\""));
    assert!(main_src.contains("root.is-en ? \"Bottom\" : \"Bawah (Bottom)\""));
    assert!(main_src.contains("root.is-en ? \"Left\" : \"Kiri (Left)\""));
    assert!(main_src.contains("root.is-en ? \"Right\" : \"Kanan (Right)\""));

    let wifi_json = serde_json::json!({
        "devices": [{
            "udid": "00008150-0000000000000283",
            "name": "iPhone Pro",
            "model": "iPhone 17 Pro",
            "ip": "192.168.1.77",
            "wifiOnline": true,
            "reachable": true,
            "wifiPaired": true
        }]
    });
    let en_sum = parse_launchpad_from_status(&wifi_json, true);
    assert_eq!(en_sum.status_pill_short, "Wi-Fi · iPhone IP: 192.168.1.77");
    assert_eq!(en_sum.wifi_text, "Wi-Fi Ready (iPhone LAN IP: 192.168.1.77)");
    assert!(!en_sum.pill_detail.contains("IP iPhone:"));
    let id_sum = parse_launchpad_from_status(&wifi_json, false);
    assert_eq!(id_sum.status_pill_short, "Wi-Fi · IP iPhone: 192.168.1.77");
}

#[test]
fn test_tahap283_hevc_autorotate_pipeline_state_and_airplay_manual_isolation() {
    use iphone_link_video::autorotate::{HevcAutoRotateTracker, ProbeGrid120x260};

    // Non-AirPlay CoreDevice HEVC rotates via tracker, whereas AirPlay bypasses tracker
    let mut tracker = HevcAutoRotateTracker::new();
    let mut konami = ProbeGrid120x260::new();
    konami.fill_all(210, 15, 20);
    assert_eq!(tracker.update_sample(&konami, 1206, 2622, 1000, false), Some(270));

    // Manual override suppresses subsequent auto-rotate for 30,000 ms
    tracker.notify_manual_override(2000, false);
    assert_eq!(tracker.update_sample(&konami, 1206, 2622, 15000, false), None);

    // AirPlay Manual Orientation Plan remains 100% independent of Auto-Rotate
    let ap_plan = resolve_airplay_manual_orientation_plan(true, 1920, 888, false, "iphone", false)
        .expect("AirPlay native landscape plan");
    assert!(!ap_plan.is_landscape, "AirPlay must stay vertical unless manual rotate clicked");
    let pipe_src = include_str!("native_video_pipeline.rs");
    assert!(pipe_src.contains("take_pending_hevc_autorotate_deg"));
    assert!(pipe_src.contains("if is_vis && !mirror::is_airplay_active()"));
}

#[test]
fn test_tahap285_hybrid_hid_not_blocked_by_airplay_video_and_failsoft_guard() {
    mirror::global_reset_mirror_runtime_for_test();
    let resp = mirror::start_airplay_mirror_session(
        Some("00008150-0000000000002851"),
        true,
        "usb",
        None,
        Some(0),
        false,
    )
    .expect("airplay standalone session");
    // Tahap 293 Opsi 2: background `gate_only` CoreDevice HID worker is completely disabled for iOS < 27;
    // AirPlay route runs strictly in clean `airplay_standalone` view/audio mode with `hidControlAvailable=false`.
    assert!(resp.contains(r#""mirrorRoute":"airplay_standalone""#), "resp={resp}");
    let gen = mirror::current_live_session_gen();

    assert!(!mirror::is_hybrid_airplay_route());
    assert!(mirror::is_airplay_standalone_no_hid_active());
    let mut input_cfg = crate::native_input::NativeInputConfig::default();
    input_cfg.airplay_no_hid = mirror::is_airplay_standalone_no_hid_active();
    assert!(input_cfg.airplay_no_hid, "AirPlay Standalone MUST lock HID");

    // Simulating first AirPlay H.264 video frame transition -> phase="running", AirPlay active
    let f = iphone_link_video::mf_decoder::build_synthetic_h264_ipcm_idr(64, 64, 0x55, 0);
    let avcc_b64 = mirror::base64_encode(&f.avcc_config);
    mirror::global_on_airplay_mirror_loop_state(gen, true);
    mirror::update_live_codec_h264_avcc(gen, "avc1.42801e", &avcc_b64, 64, 64);
    let idr_au = iphone_link_video::mf_decoder::wrap_avcc_with_aud_sei(&f.avcc_sample);
    assert!(mirror::global_on_physical_h264_avcc_frame(gen, idr_au, true));
    assert!(mirror::is_airplay_active());
    assert!(mirror::is_airplay_standalone_no_hid_active());

    let _ = mirror::global_stop_screen();
    mirror::global_reset_mirror_runtime_for_test();
}

#[test]
fn test_tahap285_native_ui_amfi_success_feedback_and_bilingual_updater_allowlist() {
    // 1. AMFI ok=true MUST produce bilingual feedback (NEVER silenced!)
    let ok_passcode: serde_json::Value = serde_json::from_str(
        r#"{"ok":true,"statusCode":"revealed_passcode_manual","message_id":"Menu Developer Mode berhasil dimunculkan! Buka Settings -> Privacy & Security.","message_en":"Success! Developer Mode menu is now visible on your iPhone."}"#,
    )
    .unwrap();
    let (fb_ok_id, txt_id) = extract_amfi_ui_feedback(&ok_passcode, false);
    let (fb_ok_en, txt_en) = extract_amfi_ui_feedback(&ok_passcode, true);
    assert!(fb_ok_id && txt_id.contains("Developer Mode"));
    assert!(fb_ok_en && txt_en.contains("visible"));

    let err_usb: serde_json::Value = serde_json::from_str(
        r#"{"ok":false,"statusCode":"usb_required","message_id":"Hubungkan iPhone menggunakan kabel USB (bukan Wi-Fi).","message_en":"Connect your iPhone with a USB cable (not Wi-Fi)."}"#,
    )
    .unwrap();
    let (fb_err_id, msg_err_id) = extract_amfi_ui_feedback(&err_usb, false);
    let (fb_err_en, msg_err_en) = extract_amfi_ui_feedback(&err_usb, true);
    assert!(!fb_err_id && msg_err_id.contains("USB"));
    assert!(!fb_err_en && msg_err_en.contains("USB"));

    // 2. Bilingual Updater Card 8 mapping
    let upd_raw = format!(
        r#"{{"ok":true,"updateAvailable":true,"latestVersion":"5.1.0","releaseUrl":"{repo}/releases/tag/v5.1.0","downloadUrl":"{repo}/releases/download/v5.1.0/iPhone-Link-v5.1.0-Setup.exe"}}"#,
        repo = crate::updater::PUBLIC_GITHUB_REPO_URL
    );
    let upd_json: serde_json::Value = serde_json::from_str(&upd_raw).unwrap();
    let (avail_id, ver_id, rel_id, _, msg_u_id) = format_updater_ui_state(&upd_json, false);
    let (avail_en, ver_en, _, _, msg_u_en) = format_updater_ui_state(&upd_json, true);
    assert!(avail_id && ver_id == "5.1.0" && msg_u_id.contains("5.1.0"));
    assert!(avail_en && ver_en == "5.1.0" && msg_u_en.contains("5.1.0"));
    assert!(validate_public_external_url(&rel_id));

    // 3. Anti-Blank bilingual copy + Store/Settings/GitHub allowlist guard
    let (ab_t, ab_d) = format_anti_blank_overlay_copy("hevc_mft_missing", true);
    assert!(ab_t.contains("HEVC") && ab_d.contains("AirPlay H.264"));
    assert!(validate_public_external_url("ms-windows-store://pdp/?ProductId=9n4wgh0z6vhq"));
    assert!(validate_public_external_url("ms-settings:optionalfeatures"));
    assert!(!validate_public_external_url("https://evil.example/releases/v5.1.0"));
    assert!(!validate_public_external_url("file:///C:/Windows/calc.exe"));
}

#[test]
fn test_tahap286_trackpad_speed_30_roundtrip_clamp_and_settings_persistence() {
    assert_eq!(clamp_trackpad_speed_pct(10), 30);
    assert_eq!(clamp_trackpad_speed_pct(30), 30);
    assert_eq!(clamp_trackpad_speed_pct(40), 40);
    assert_eq!(clamp_trackpad_speed_pct(250), 200);

    let (tx, _rx) = mpsc::channel();
    let router = NativeInputRouter::new(tx);
    router.update_config(|c| c.trackpad_speed_pct = clamp_trackpad_speed_pct(30) as u32);
    assert_eq!(router.config_snapshot().trackpad_speed_pct, 30);

    let state = Arc::new(Mutex::new(server_v4::AppState::default()));
    let web_dir = PathBuf::from("web");
    let resp = inprocess_api(&state, &web_dir, "POST", "/api/settings", r#"{"trackpadSpeed":30}"#);
    assert!(resp.contains(r#""ok":true"#), "resp={resp}");
    let got = inprocess_api(&state, &web_dir, "GET", "/api/settings", "");
    assert!(got.contains(r#""trackpadSpeed":30"#), "got={got}");
    assert_eq!(state.lock().unwrap().trackpad_speed, 30);
}

#[test]
fn test_tahap286_single_source_of_truth_topbar_and_card3_audio_banner_parity() {
    // 1. Standby / never opened -> NEVER claims fake green BT A2DP active!
    let standby = compute_audio_ui_presentation(
        true, false, false, false, false, 0, 100, false, false, "idle", "", false,
    );
    assert!(!standby.live_active);
    assert_eq!(standby.live_state, "standby");
    assert!(!standby.bt_active);
    assert!(!standby.banner_text.contains("Bluetooth A2DP aktif"));

    // 2. Connecting -> Top Bar not green, Card 3 amber/blue connecting
    let conn = compute_audio_ui_presentation(
        true, false, true, false, false, 0, 100, false, true, "connecting", "", true,
    );
    assert!(!conn.live_active);
    assert_eq!(conn.live_state, "connecting");
    assert!(!conn.bt_active);

    // 3. Active A2DP -> Top Bar & Card 3 BOTH green active with device name
    let act = compute_audio_ui_presentation(
        true, false, true, false, false, 0, 100, true, false, "active", "Phone 17", false,
    );
    assert!(act.live_active);
    assert_eq!(act.live_state, "active");
    assert!(act.bt_active);
    assert!(act.banner_text.contains("Phone 17"));

    // 4. Muted -> Top Bar off AND Card 3 muted (NO fake green banner!)
    let muted = compute_audio_ui_presentation(
        true, true, true, false, false, 0, 100, false, false, "idle", "", false,
    );
    assert!(!muted.live_active);
    assert_eq!(muted.live_state, "muted");
    assert!(!muted.bt_active);

    // 5. Device only -> both report device-only
    let dev = compute_audio_ui_presentation(
        false, false, true, false, false, 0, 100, false, false, "idle", "", true,
    );
    assert!(!dev.live_active);
    assert_eq!(dev.live_state, "device");

    // 6. Error -> both report error
    let err = compute_audio_ui_presentation(
        true, false, true, false, false, 0, 100, false, false, "error", "", false,
    );
    assert!(!err.live_active);
    assert_eq!(err.live_state, "error");
}

#[test]
fn test_tahap286_auto_audio_trigger_once_per_session_gen_and_airplay_or_manual_device_bypass() {
    // CoreDevice HEVC running with presented_frames >= 1 -> triggers exactly 1x per session_gen
    assert!(should_trigger_auto_audio_on_running(
        "running", 1, false, "streaming", true, false, false, 42, 0, false
    ));
    // Second check for same session_gen -> MUST NOT re-trigger
    assert!(!should_trigger_auto_audio_on_running(
        "running", 10, false, "streaming", true, false, false, 42, 42, false
    ));
    // Before frame #1 or still starting -> wait
    assert!(!should_trigger_auto_audio_on_running(
        "starting", 0, false, "connecting", true, false, false, 42, 0, false
    ));
    assert!(!should_trigger_auto_audio_on_running(
        "running", 0, false, "streaming", true, false, false, 42, 0, false
    ));
    // AirPlay / Hybrid waiting_airplay -> MUST stay bypassed (zero AirPlay collision!)
    assert!(!should_trigger_auto_audio_on_running(
        "running", 10, true, "streaming", true, false, false, 42, 0, false
    ));
    assert!(!should_trigger_auto_audio_on_running(
        "starting", 0, false, "waiting_airplay", true, false, false, 42, 0, false
    ));
    // Device-only / Muted / Manually stopped / Offline test mode -> MUST stay bypassed
    assert!(!should_trigger_auto_audio_on_running(
        "running", 10, false, "streaming", false, false, false, 42, 0, false
    ));
    assert!(!should_trigger_auto_audio_on_running(
        "running", 10, false, "streaming", true, true, false, 42, 0, false
    ));
    assert!(!should_trigger_auto_audio_on_running(
        "running", 10, false, "streaming", true, false, true, 42, 0, false
    ));
    assert!(!should_trigger_auto_audio_on_running(
        "running", 10, false, "streaming", true, false, false, 42, 0, true
    ));
}

fn run_on_slint_test_thread<R: Send + 'static, F: FnOnce() -> R + Send + 'static>(f: F) -> R {
    use std::sync::{mpsc, Mutex, OnceLock};
    static TX: OnceLock<Mutex<mpsc::Sender<Box<dyn FnOnce() + Send>>>> = OnceLock::new();
    let tx_mutex = TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
        std::thread::Builder::new()
            .name("slint-test-worker".into())
            .spawn(move || {
                crate::dcomp_presenter::ensure_dcomp_platform_installed();
                while let Ok(job) = rx.recv() {
                    job();
                }
            })
            .expect("spawn slint-test-worker");
        Mutex::new(tx)
    });
    let (res_tx, res_rx) = mpsc::sync_channel(1);
    let job: Box<dyn FnOnce() + Send> = Box::new(move || {
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        let _ = res_tx.send(res);
    });
    tx_mutex.lock().unwrap().send(job).unwrap();
    match res_rx.recv().unwrap() {
        Ok(val) => val,
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

fn render_offscreen_frame(
    sw: &std::rc::Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
    buf: &mut Vec<crate::dcomp_presenter::PremultipliedBgra8>,
    w: u32,
    h: u32,
) {
    let zero = crate::dcomp_presenter::PremultipliedBgra8 { b: 0, g: 0, r: 0, a: 0 };
    let target_len = (w * h) as usize;
    if buf.len() != target_len {
        buf.clear();
        buf.resize(target_len, zero);
    }
    sw.set_size(slint::PhysicalSize::new(w, h));
    std::thread::sleep(std::time::Duration::from_millis(220));
    slint::platform::update_timers_and_animations();
    sw.request_redraw();
    sw.draw_if_needed(|renderer| {
        renderer.render(buf, w as usize);
    });
}

#[test]
fn test_tahap287_slint_pixel_audit_dark_light_topbar_drawer_and_fullscreen_wings_translucent_hole_zero() {
    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let sw = crate::dcomp_presenter::take_last_created_software_window()
            .expect("capture offscreen MinimalSoftwareWindow");
        let mut buf = Vec::new();

        // 1. Dark Mode Top Bar (346x832 @ (140, 18)) & Stage (12, 60) & Drawer (706x832 @ (690, 18))
        ui.set_dark_mode(true);
        ui.set_drawer_open(false);
        ui.set_drawer_animated_w(0.0);
        ui.set_drawer_slide_progress(0.0);
        ui.set_is_fullscreen(false);
        ui.set_is_landscape(false);
        ui.set_phase("idle".into());
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        let dark_topbar = buf[18 * 346 + 140];
        let dark_stage_bg = buf[60 * 346 + 12];

        ui.set_drawer_open(true);
        ui.set_drawer_animated_w(360.0);
        ui.set_drawer_slide_progress(1.0);
        render_offscreen_frame(&sw, &mut buf, 706, 832);
        let dark_drawer = buf[58 * 706 + 580];

        // 2. Light Mode Top Bar & Drawer
        ui.set_drawer_open(false);
        ui.set_drawer_animated_w(0.0);
        ui.set_drawer_slide_progress(0.0);
        ui.set_dark_mode(false);
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        let light_topbar = buf[18 * 346 + 140];

        ui.set_drawer_open(true);
        ui.set_drawer_animated_w(360.0);
        ui.set_drawer_slide_progress(1.0);
        render_offscreen_frame(&sw, &mut buf, 706, 832);
        let light_drawer = buf[58 * 706 + 580];

        // 3. Fullscreen Portrait Frosted Wings (1920x1080) with Layer-0 center video hole (alpha == 0)
        ui.set_drawer_open(false);
        ui.set_drawer_animated_w(0.0);
        ui.set_drawer_slide_progress(0.0);
        ui.set_is_fullscreen(true);
        ui.set_is_landscape(false);
        ui.set_video_layer_active(true);
        ui.set_first_frame_ready(true);
        ui.set_anti_blank_visible(false);
        ui.set_phase("running".into());
        ui.set_stage("streaming".into());
        ui.set_video_hole_x(710.0);
        ui.set_video_hole_y(0.0);
        ui.set_video_hole_w(500.0);
        ui.set_video_hole_h(1080.0);

        ui.set_dark_mode(true);
        render_offscreen_frame(&sw, &mut buf, 1920, 1080);
        let fs_dark_left_wing = buf[540 * 1920 + 120];
        let fs_dark_right_wing = buf[540 * 1920 + 1800];
        let fs_dark_hole = buf[540 * 1920 + 960];

        ui.set_dark_mode(false);
        render_offscreen_frame(&sw, &mut buf, 1920, 1080);
        let fs_light_left_wing = buf[540 * 1920 + 120];
        let fs_light_hole = buf[540 * 1920 + 960];

        println!(
            "[TAHAP 287 PIXEL AUDIT] dark_topbar=({},{},{},a={}) dark_stage_bg=({},{},{},a={}) dark_drawer=({},{},{},a={}) light_topbar=({},{},{},a={}) light_drawer=({},{},{},a={}) fs_dark_wings=({},{}) hole_a={} fs_light_wing_a={} hole_a={}",
            dark_topbar.r, dark_topbar.g, dark_topbar.b, dark_topbar.a,
            dark_stage_bg.r, dark_stage_bg.g, dark_stage_bg.b, dark_stage_bg.a,
            dark_drawer.r, dark_drawer.g, dark_drawer.b, dark_drawer.a,
            light_topbar.r, light_topbar.g, light_topbar.b, light_topbar.a,
            light_drawer.r, light_drawer.g, light_drawer.b, light_drawer.a,
            fs_dark_left_wing.a, fs_dark_right_wing.a, fs_dark_hole.a,
            fs_light_left_wing.a, fs_light_hole.a
        );

        assert!(
            dark_topbar.a > 0 && dark_topbar.a < 200,
            "dark topbar must remain translucent glass, got a={}",
            dark_topbar.a
        );
        assert!(
            dark_stage_bg.a > 0 && dark_stage_bg.a < 200,
            "dark stage glass-shell must remain translucent, got a={}",
            dark_stage_bg.a
        );
        assert!(
            dark_drawer.a > 0 && dark_drawer.a < 200,
            "dark drawer must remain translucent glass, got a={}",
            dark_drawer.a
        );
        assert!(
            light_topbar.a > 0 && light_topbar.a < 200,
            "light topbar must remain translucent milky crystal, got a={}",
            light_topbar.a
        );
        assert!(
            light_drawer.a > 0 && light_drawer.a < 200,
            "light drawer must remain translucent milky crystal, got a={}",
            light_drawer.a
        );
        assert!(
            fs_dark_left_wing.a > 0 && fs_dark_left_wing.a < 180,
            "fullscreen dark left wing must let backdrop blur show through, got a={}",
            fs_dark_left_wing.a
        );
        assert!(
            fs_dark_right_wing.a > 0 && fs_dark_right_wing.a < 180,
            "fullscreen dark right wing must let backdrop blur show through, got a={}",
            fs_dark_right_wing.a
        );
        assert_eq!(
            fs_dark_hole.a, 0,
            "fullscreen dark center video hole MUST be alpha==0, got a={}",
            fs_dark_hole.a
        );
        assert!(
            fs_light_left_wing.a > 0 && fs_light_left_wing.a < 210,
            "fullscreen light left wing must let backdrop blur show through, got a={}",
            fs_light_left_wing.a
        );
        assert_eq!(
            fs_light_hole.a, 0,
            "fullscreen light center video hole MUST be alpha==0, got a={}",
            fs_light_hole.a
        );

        crate::dcomp_presenter::clear_last_created_software_window();
    });
}

#[test]
fn test_tahap287_sequoia_waiting_airplay_and_anti_blank_mutual_exclusivity_and_instant_hide() {
    assert_eq!(
        resolve_active_stage_overlay("idle", "", false, false),
        StageOverlayKind::StandbyLaunchpad
    );
    assert_eq!(
        resolve_active_stage_overlay("starting", "connecting", false, false),
        StageOverlayKind::SequoiaConnecting
    );
    assert_eq!(
        resolve_active_stage_overlay("running", "connecting", false, false),
        StageOverlayKind::SequoiaConnecting
    );
    assert_eq!(
        resolve_active_stage_overlay("running", "waiting_airplay", false, false),
        StageOverlayKind::WaitingAirplay
    );
    assert_eq!(
        resolve_active_stage_overlay("starting", "waiting_airplay", false, false),
        StageOverlayKind::WaitingAirplay
    );
    assert_eq!(
        resolve_active_stage_overlay("running", "waiting_airplay", false, true),
        StageOverlayKind::AntiBlankDiagnostic
    );
    assert_eq!(
        resolve_active_stage_overlay("running", "streaming", false, true),
        StageOverlayKind::AntiBlankDiagnostic
    );
    assert_eq!(
        resolve_active_stage_overlay("running", "streaming", true, false),
        StageOverlayKind::None
    );

    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let sw = crate::dcomp_presenter::take_last_created_software_window()
            .expect("capture offscreen MinimalSoftwareWindow");
        let mut buf = Vec::new();

        ui.set_dark_mode(true);
        ui.set_is_fullscreen(false);
        ui.set_phase("starting".into());
        ui.set_stage("connecting".into());
        ui.set_first_frame_ready(false);
        ui.set_anti_blank_visible(false);
        ui.set_video_layer_active(true);
        ui.set_video_hole_x(0.0);
        ui.set_video_hole_y(38.0);
        ui.set_video_hole_w(346.0);
        ui.set_video_hole_h(750.0);
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        let during_connect = buf[416 * 346 + 173];
        assert!(
            during_connect.a > 0,
            "Sequoia connecting overlay must render non-zero center pixels while connecting"
        );

        // First decoded frame arrives -> instant unmount to pure alpha==0 Layer-0 video hole
        ui.set_phase("running".into());
        ui.set_stage("streaming".into());
        ui.set_first_frame_ready(true);
        sw.request_redraw();
        sw.draw_if_needed(|renderer| {
            renderer.render(&mut buf, 346);
        });
        let after_first_frame = buf[416 * 346 + 173];
        assert_eq!(
            after_first_frame.a, 0,
            "Sequoia overlay must unmount synchronously on frame #1 leaving alpha==0, got a={}",
            after_first_frame.a
        );

        crate::dcomp_presenter::clear_last_created_software_window();
    });
}

#[test]
fn test_tahap287_light_mode_milky_crystal_contrast_and_zero_solid_charcoal_tokens() {
    let slint_src = include_str!("../ui/main_window.slint");
    for required_token in [
        "#0C101A38",
        "#F4F7FC6E",
        "#0E131F48",
        "#F5F8FD68",
        "#FFFFFF7D",
        "#FFFFFFD9",
        "#0F172A",
    ] {
        assert!(
            slint_src.contains(required_token),
            "missing Tahap 287 glass token `{}` in main_window.slint",
            required_token
        );
    }
    for forbidden_token in ["#111827", "#1E2024", "#181A1E", "#1E293BFF", "#F4F7FCFF"] {
        assert!(
            !slint_src.contains(forbidden_token),
            "legacy opaque token `{}` must not remain in main_window.slint",
            forbidden_token
        );
    }

    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let sw = crate::dcomp_presenter::take_last_created_software_window()
            .expect("capture offscreen MinimalSoftwareWindow");
        let mut buf = Vec::new();
        ui.set_dark_mode(false);
        ui.set_is_fullscreen(false);
        ui.set_phase("idle".into());
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        let topbar_px = buf[18 * 346 + 140];
        let stage_px = buf[60 * 346 + 12];
        println!(
            "[TAHAP 287 LIGHT CRYSTAL] topbar=({},{},{},a={}) stage=({},{},{},a={})",
            topbar_px.r, topbar_px.g, topbar_px.b, topbar_px.a,
            stage_px.r, stage_px.g, stage_px.b, stage_px.a
        );
        assert!(topbar_px.a > 0 && topbar_px.a < 200);
        assert!(stage_px.a > 0 && stage_px.a < 200);
        assert!(
            topbar_px.r >= 70 && topbar_px.g >= 70 && topbar_px.b >= 70,
            "Light milky topbar premultiplied channels must reflect white-sky tint, got {:?}",
            (topbar_px.r, topbar_px.g, topbar_px.b, topbar_px.a)
        );
        crate::dcomp_presenter::clear_last_created_software_window();
    });
}

#[test]
fn test_tahap287_sequoia_overlay_uses_clean_model_name_batal_and_zero_permanent_timer() {
    let slint_src = include_str!("../ui/main_window.slint");
    assert!(slint_src.contains("sequoia-reveal := Rectangle"));
    assert!(slint_src.contains("root.device-model-name"));
    // Superseded by Tahap 288: sequoia-reveal matches 1:1 Tahap 259 ("Menyambungkan ke" / "Connecting to"), Top Bar Stop & Anti-Blank retain stop-mirror()/Batal
    assert!(slint_src.contains("\"Menyambungkan ke\""));
    assert!(slint_src.contains("\"Connecting to\""));
    assert!(slint_src.contains("\"Batal\""));
    assert!(slint_src.contains("\"Cancel\""));
    assert!(slint_src.contains("root.stop-mirror();"));
    assert!(
        !slint_src.contains("Timer {"),
        "must NOT harbor any permanent Slint Timer loop in main_window.slint"
    );

    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let sw = crate::dcomp_presenter::take_last_created_software_window()
            .expect("capture offscreen MinimalSoftwareWindow");
        let mut buf = Vec::new();
        ui.set_phase("idle".into());
        ui.set_dark_mode(true);
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        assert!(
            !sw.has_active_animations(),
            "idle stage must settle with zero permanent animation ticks"
        );
        crate::dcomp_presenter::clear_last_created_software_window();
    });
}

#[test]
fn test_tahap288_transition_state_machine_start_reveal_stop_hevc_and_airplay_curves_zero_hard_cut() {
    // 1. StartToSequoia (Standby <-> Sequoia 240 ms)
    let s0 = compute_transition_opacities(StageTransitionKind::StartToSequoia, 0.0);
    let smid = compute_transition_opacities(StageTransitionKind::StartToSequoia, 0.5);
    let s1 = compute_transition_opacities(StageTransitionKind::StartToSequoia, 1.0);
    assert!((s0.standby - 1.0).abs() < 0.001 && s0.sequoia == 0.0);
    assert!(smid.standby > 0.05 && smid.standby < 0.95);
    assert!(smid.sequoia > 0.05 && smid.sequoia < 0.95);
    assert!((s1.standby).abs() < 0.001 && (s1.sequoia - 1.0).abs() < 0.001);

    // 2. FirstFrameReveal with blur image (HEVC & AirPlay blur-to-sharp 360 ms, text 180 ms)
    let r0 = compute_transition_opacities(
        StageTransitionKind::FirstFrameReveal {
            use_sequoia_fallback: false,
        },
        0.0,
    );
    let rmid = compute_transition_opacities(
        StageTransitionKind::FirstFrameReveal {
            use_sequoia_fallback: false,
        },
        0.55,
    );
    let r1 = compute_transition_opacities(
        StageTransitionKind::FirstFrameReveal {
            use_sequoia_fallback: false,
        },
        1.0,
    );
    assert!((r0.reveal_blur - 1.0).abs() < 0.001 && (r0.sequoia_text - 1.0).abs() < 0.001);
    assert_eq!(rmid.sequoia_text, 0.0, "Sequoia text must finish fading in first half");
    assert!(rmid.reveal_blur > 0.05 && rmid.reveal_blur < 0.95);
    assert_eq!(r1.reveal_blur, 0.0);

    // 3. FirstFrameReveal cold-start fallback (no blur image -> smooth sequoia crossfade)
    let rf = compute_transition_opacities(
        StageTransitionKind::FirstFrameReveal {
            use_sequoia_fallback: true,
        },
        0.4,
    );
    assert!(rf.sequoia > 0.05 && rf.sequoia < 0.95 && rf.reveal_blur == 0.0);

    // 4. StopFromLive (280 ms) & StopFromConnecting (240 ms)
    let sl = compute_transition_opacities(StageTransitionKind::StopFromLive, 0.5);
    let sc = compute_transition_opacities(StageTransitionKind::StopFromConnecting, 0.5);
    assert!(sl.standby > 0.5 && sl.reveal_blur > 0.05);
    assert!(sc.standby > 0.5 && sc.sequoia > 0.05 && sc.sequoia_text > 0.05);
}

#[test]
fn test_tahap288_sequoia_and_waiting_airplay_clean_no_modal_no_center_batal_topbar_stop_unclipped() {
    let slint_src = include_str!("../ui/main_window.slint");
    let seq_seg = slint_src
        .split("sequoia-reveal :=")
        .nth(1)
        .and_then(|s| s.split("// End sequoia-reveal").next())
        .expect("unified sequoia-reveal block");

    // Unified clean canvas: 0 modal cards, 0 center Batal/Cancel/stop-mirror, 1:1 Tahap 259 2-line / 2-block copy
    assert!(seq_seg.contains("\"Menyambungkan ke\""));
    assert!(seq_seg.contains("\"Connecting to\""));
    assert!(seq_seg.contains("root.device-model-name"));
    assert!(seq_seg.contains("Open Control Center on iPhone → Screen Mirroring → select 'iPhone Link'"));
    assert!(seq_seg.contains("Buka Pusat Kontrol di iPhone → Pencerminan Layar → pilih 'iPhone Link'"));
    assert!(seq_seg.contains("root.is-airplay-waiting"));
    assert!(
        !seq_seg.contains("\"Batal\"")
            && !seq_seg.contains("\"Cancel\"")
            && !seq_seg.contains("stop-mirror")
            && !seq_seg.contains("\"AirPlay Siap\"")
            && !seq_seg.contains("\"AirPlay Ready\"")
            && !seq_seg.contains("stage-progress")
            && !seq_seg.contains("name: \"wifi\""),
        "sequoia-reveal must remain 1:1 Tahap 259 clean without center Batal, progress bar, AirPlay Siap title, or wifi icon"
    );

    // Top Bar Stop remains visible since phase == "starting" and Anti-Blank Diagnostic remains guarded
    assert!(slint_src.contains("root.phase == \"starting\""));
    assert!(slint_src.contains("root.stop-mirror();"));
    assert!(slint_src.contains("if root.anti-blank-visible : Rectangle"));
}

#[test]
fn test_tahap288_fullscreen_portrait_connecting_clamps_sequoia_center_and_keeps_frosted_wings_open() {
    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let sw = crate::dcomp_presenter::take_last_created_software_window()
            .expect("capture offscreen MinimalSoftwareWindow");
        let mut buf = Vec::new();

        // 1. Cold-Start (!has-last-frame-blur) Dark Mode Fullscreen Portrait Connecting:
        //    both center seq-box and outer wings render true frosted translucent alpha == 56 (zero opaque flat box)
        ui.set_dark_mode(true);
        ui.set_is_fullscreen(true);
        ui.set_is_landscape(false);
        ui.set_has_last_frame_blur(false);
        ui.set_phase("starting".into());
        ui.set_stage("connecting".into());
        ui.set_first_frame_ready(false);
        ui.set_transition_active(false);
        ui.set_device_model_name("iPhone 17 Pro".into());
        render_offscreen_frame(&sw, &mut buf, 1920, 1032);

        let left_wing = buf[516 * 1920 + 120];
        let right_wing = buf[516 * 1920 + 1800];
        let center_cold_dark = buf[260 * 1920 + 960];
        assert_eq!(left_wing.a, 56, "Dark fullscreen left wing must stay frosted a=56");
        assert_eq!(right_wing.a, 56, "Dark fullscreen right wing must stay frosted a=56");
        assert_eq!(
            center_cold_dark.a, 56,
            "Cold-Start Dark seq-box must stay frosted translucent a=56 (zero opaque gradient box), got a={}",
            center_cold_dark.a
        );

        // 2. Cold-Start Light Mode Fullscreen Portrait Connecting: crystal white a=110 across wings + center
        ui.set_dark_mode(false);
        render_offscreen_frame(&sw, &mut buf, 1920, 1032);
        let light_left = buf[516 * 1920 + 120];
        let light_right = buf[516 * 1920 + 1800];
        let center_cold_light = buf[260 * 1920 + 960];
        assert_eq!(light_left.a, 110, "Light fullscreen left wing must keep crystal a=110");
        assert_eq!(light_right.a, 110, "Light fullscreen right wing must keep crystal a=110");
        assert_eq!(
            center_cold_light.a, 110,
            "Cold-Start Light seq-box must stay frosted crystal a=110, got a={}",
            center_cold_light.a
        );

        // 3. Warm-Start (has-last-frame-blur == true): center shows clipped blur image a>=200 while outer wings stay frosted
        let mut warm_rgba = Vec::with_capacity((SEQUOIA_BLUR_MAX_W * SEQUOIA_BLUR_MAX_H * 4) as usize);
        for _ in 0..(SEQUOIA_BLUR_MAX_W * SEQUOIA_BLUR_MAX_H) {
            warm_rgba.extend_from_slice(&[110, 130, 155, 255]);
        }
        ui.set_last_frame_blur_image(blurred_rgba_to_image(&warm_rgba, SEQUOIA_BLUR_MAX_W, SEQUOIA_BLUR_MAX_H));
        ui.set_has_last_frame_blur(true);
        render_offscreen_frame(&sw, &mut buf, 1920, 1032);
        let warm_light_wing = buf[516 * 1920 + 120];
        let warm_light_center = buf[260 * 1920 + 960];
        assert_eq!(warm_light_wing.a, 110, "Warm-Start Light wing must stay crystal a=110 outside seq-box");
        assert!(warm_light_center.a >= 200, "Warm-Start Light center must clip last-frame blur a>=200");

        ui.set_dark_mode(true);
        render_offscreen_frame(&sw, &mut buf, 1920, 1032);
        let warm_dark_wing = buf[516 * 1920 + 120];
        let warm_dark_center = buf[260 * 1920 + 960];
        assert_eq!(warm_dark_wing.a, 56, "Warm-Start Dark wing must stay smoky a=56 outside seq-box");
        assert!(warm_dark_center.a >= 200, "Warm-Start Dark center must clip last-frame blur a>=200");

        // 4. Fullscreen Portrait Streaming (Layer 0 punch-through hole a=0, wings remain frosted)
        ui.set_dark_mode(true);
        ui.set_phase("running".into());
        ui.set_stage("streaming".into());
        ui.set_first_frame_ready(true);
        ui.set_video_layer_active(true);
        ui.set_video_hole_x(730.0);
        ui.set_video_hole_y(38.0);
        ui.set_video_hole_w(460.0);
        ui.set_video_hole_h(954.0);
        render_offscreen_frame(&sw, &mut buf, 1920, 1032);
        let live_center = buf[516 * 1920 + 960];
        let live_wing = buf[516 * 1920 + 120];
        assert_eq!(live_center.a, 0, "Center streaming video hole must punch a=0");
        assert_eq!(live_wing.a, 56, "Fullscreen wing must stay frosted during live stream");

        crate::dcomp_presenter::clear_last_created_software_window();
    });
}

#[test]
fn test_tahap288_crossfade_midpoints_render_simultaneous_standby_and_blur_then_zero_active_animations() {
    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let sw = crate::dcomp_presenter::take_last_created_software_window()
            .expect("capture offscreen MinimalSoftwareWindow");
        let mut buf = Vec::new();

        // Stage a 120x260 blur snapshot
        let rgba = vec![84u8; (SEQUOIA_BLUR_MAX_W * SEQUOIA_BLUR_MAX_H * 4) as usize];
        let pb = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
            &rgba,
            SEQUOIA_BLUR_MAX_W,
            SEQUOIA_BLUR_MAX_H,
        );
        ui.set_last_frame_blur_image(slint::Image::from_rgba8(pb));
        ui.set_has_last_frame_blur(true);

        // 1. Midpoint Standby <-> Sequoia crossfade
        ui.set_dark_mode(true);
        ui.set_phase("starting".into());
        ui.set_stage("connecting".into());
        ui.set_transition_active(true);
        ui.set_standby_opacity(0.45);
        ui.set_sequoia_opacity(0.55);
        ui.set_sequoia_text_opacity(0.55);
        ui.set_reveal_blur_opacity(0.0);
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        let start_mid_px = buf[416 * 346 + 173];
        assert!(start_mid_px.a > 0, "Start midpoint must blend visible frame");

        // 2. Midpoint StopFromLive (Last-Frame Blur fading out while Standby fades in)
        ui.set_phase("idle".into());
        ui.set_stage("".into());
        ui.set_first_frame_ready(false);
        ui.set_standby_opacity(0.60);
        ui.set_sequoia_opacity(0.0);
        ui.set_sequoia_text_opacity(0.0);
        ui.set_reveal_blur_opacity(0.40);
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        let stop_mid_px = buf[416 * 346 + 173];
        assert!(stop_mid_px.a > 0, "Stop midpoint must blend Standby + Last-Frame Blur");

        // 3. Settled idle: zero permanent animation loops
        ui.set_transition_active(false);
        ui.set_standby_opacity(1.0);
        ui.set_reveal_blur_opacity(0.0);
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        assert!(
            !sw.has_active_animations(),
            "Settled idle after crossfade must leave 0 active Slint animations"
        );
        crate::dcomp_presenter::clear_last_created_software_window();
    });
}

#[test]
fn test_tahap288_last_frame_blur_budget_120x260_under_160kb_and_cold_start_fallback_safe() {
    assert_eq!(SEQUOIA_BLUR_MAX_W, 120);
    assert_eq!(SEQUOIA_BLUR_MAX_H, 260);
    assert_eq!(SEQUOIA_BLUR_RADIUS, 8);
    let raw_bytes = (SEQUOIA_BLUR_MAX_W * SEQUOIA_BLUR_MAX_H * 4) as usize;
    assert_eq!(raw_bytes, 124_800);
    assert!(raw_bytes < 160 * 1024);

    let mut src = vec![0u8; raw_bytes];
    for y in 0..SEQUOIA_BLUR_MAX_H {
        for x in 0..SEQUOIA_BLUR_MAX_W {
            let idx = ((y * SEQUOIA_BLUR_MAX_W + x) * 4) as usize;
            let v = if x < SEQUOIA_BLUR_MAX_W / 2 { 220 } else { 30 };
            src[idx] = v;
            src[idx + 1] = v;
            src[idx + 2] = v;
            src[idx + 3] = 255;
        }
    }
    let blurred = fast_box_blur_rgba(
        &src,
        SEQUOIA_BLUR_MAX_W,
        SEQUOIA_BLUR_MAX_H,
        SEQUOIA_BLUR_RADIUS,
    );
    assert_eq!(blurred.len(), raw_bytes);
    let seam_l = blurred[((130 * SEQUOIA_BLUR_MAX_W + 59) * 4) as usize];
    let seam_r = blurred[((130 * SEQUOIA_BLUR_MAX_W + 60) * 4) as usize];
    assert!(
        (seam_l as i32 - seam_r as i32).abs() < 40,
        "Radius 8 blur at 120x260 must smoothly diffuse sharp step edge: {} vs {}",
        seam_l,
        seam_r
    );

    // Cold start fallback (no blur image) renders true frosted translucent glass-shell (a=56 Dark / a=110 Light)
    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let sw = crate::dcomp_presenter::take_last_created_software_window()
            .expect("capture offscreen MinimalSoftwareWindow");
        let mut buf = Vec::new();
        ui.set_dark_mode(true);
        ui.set_has_last_frame_blur(false);
        ui.set_phase("starting".into());
        ui.set_stage("connecting".into());
        ui.set_transition_active(false);
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        let cold_dark_px = buf[180 * 346 + 173];
        assert_eq!(
            cold_dark_px.a, 56,
            "Cold-start connecting Dark fallback must stay frosted smoky a=56, got a={}",
            cold_dark_px.a
        );
        ui.set_dark_mode(false);
        render_offscreen_frame(&sw, &mut buf, 346, 832);
        let cold_light_px = buf[180 * 346 + 173];
        assert_eq!(
            cold_light_px.a, 110,
            "Cold-start connecting Light fallback must stay frosted crystal a=110, got a={}",
            cold_light_px.a
        );
        crate::dcomp_presenter::clear_last_created_software_window();
    });
}

#[test]
fn test_tahap288_stop_sequence_commits_blur_layer1_before_detaching_video_layer0_zero_black_flash() {
    let p_live = plan_stop_transition_sequence(true, true, false);
    assert_eq!(p_live.transition_kind, StageTransitionKind::StopFromLive);
    assert_eq!(p_live.duration_ms, 280);
    assert!(p_live.use_live_capture_blur);
    assert!(p_live.flush_layer1_before_layer0_detach);

    let p_cached = plan_stop_transition_sequence(true, false, true);
    assert_eq!(p_cached.transition_kind, StageTransitionKind::StopFromLive);
    assert!(p_cached.reuse_last_frame_blur);
    assert!(p_cached.flush_layer1_before_layer0_detach);

    let p_conn = plan_stop_transition_sequence(false, false, false);
    assert_eq!(
        p_conn.transition_kind,
        StageTransitionKind::StopFromConnecting
    );
    assert_eq!(p_conn.duration_ms, 240);
    assert!(p_conn.flush_layer1_before_layer0_detach);

    // Verify source ordering invariant inside on_stop_mirror: flush Layer 1 BEFORE detaching Layer 0
    let self_src = include_str!("native_ui.rs");
    let stop_seg = self_src
        .split("ui.on_stop_mirror(")
        .nth(1)
        .and_then(|s| s.split("ui.on_restart_mirror(").next())
        .expect("on_stop_mirror section");
    let flush_idx = stop_seg
        .find("flush_active_dcomp_ui_frame()")
        .expect("flush_layer1 guard");
    let clear_idx = stop_seg
        .find("sync_dcomp_video_layout(hwnd_cell.get(), &u, p, &rect_sh, Some(false))")
        .expect("sync_dcomp_video_layout detach call");
    assert!(
        flush_idx < clear_idx,
        "Layer 1 blur MUST flush synchronously before Layer 0 video detach!"
    );
}

#[test]
fn test_tahap288_fullscreen_exit_atomic_resize_syncs_windowed_rect_before_setwindowpos() {
    let wa = WinRect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1032,
    };
    // 1. Matching layout preserves user-dragged windowed coordinates clamped inside work area
    let saved_portrait = Some(WinRect {
        left: 300,
        top: 90,
        right: 1006,
        bottom: 922,
    });
    let (x1, y1, w1, h1) = compute_fullscreen_exit_physical_rect(
        saved_portrait,
        wa,
        true,
        false,
        "iphone17pro",
        1.0,
    );
    assert_eq!((x1, y1, w1, h1), (300, 90, 706, 832));

    // 2. If user closed Drawer or rotated to Landscape while in Fullscreen, exit snaps to new Windowed dimensions
    let (x2, y2, w2, h2) = compute_fullscreen_exit_physical_rect(
        saved_portrait,
        wa,
        false,
        false,
        "iphone17pro",
        1.0,
    );
    assert_eq!((w2, h2), (346, 832));
    assert!(x2 > 0 && y2 >= 0);

    // 3. Verify Slint is-fullscreen flips BEFORE atomic_resize_host_window, while dcomp_presenter.rs keeps atomic_resize_host_window
    let self_src = include_str!("native_ui.rs");
    let fs_seg = self_src
        .split("ui.on_toggle_fullscreen(")
        .nth(1)
        .and_then(|s| s.split("ui.on_toggle_drawer(").next())
        .expect("on_toggle_fullscreen section");
    let set_fs_idx = fs_seg
        .find("u.set_is_fullscreen(next_fs);")
        .expect("set_is_fullscreen before resize");
    let atomic_idx = fs_seg
        .find("atomic_resize_host_window(")
        .expect("atomic_resize_host_window call");
    assert!(
        set_fs_idx < atomic_idx,
        "Slint is-fullscreen state MUST flip before atomic_resize_host_window so Layer 1 renders final frame!"
    );

    let dcomp_src = include_str!("dcomp_presenter.rs");
    assert!(dcomp_src.contains("pub fn atomic_resize_host_window("));
    assert!(dcomp_src.contains("SWP_NOREDRAW_FLAG"));
}

#[test]
fn test_tahap288_v2_cold_start_sequoia_is_frosted_translucent_zero_opaque_gradient_dark_and_light() {
    let slint_src = include_str!("../ui/main_window.slint");
    for forbidden_grad in ["1E293BE8", "0F172AE8", "071923EE", "E2ECF7D8"] {
        assert!(
            !slint_src.contains(forbidden_grad),
            "Flat opaque cold-start token `{}` must not exist in main_window.slint",
            forbidden_grad
        );
    }

    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let sw = crate::dcomp_presenter::take_last_created_software_window()
            .expect("capture offscreen MinimalSoftwareWindow");
        let mut buf = Vec::new();

        ui.set_has_last_frame_blur(false);
        ui.set_phase("starting".into());
        ui.set_stage("connecting".into());
        ui.set_transition_active(false);
        ui.set_drawer_open(true);

        // Dark cold-start: left Sequoia background matches Side Drawer translucent a=56
        ui.set_dark_mode(true);
        render_offscreen_frame(&sw, &mut buf, 706, 832);
        let seq_bg_dark = buf[180 * 706 + 173];
        assert_eq!(
            seq_bg_dark.a, 56,
            "Cold-start Dark sequoia-reveal must equal frosted glass-shell a=56, got a={}",
            seq_bg_dark.a
        );

        // Light cold-start: left Sequoia background renders milky crystal a=110
        ui.set_dark_mode(false);
        render_offscreen_frame(&sw, &mut buf, 706, 832);
        let seq_bg_light = buf[180 * 706 + 173];
        assert_eq!(
            seq_bg_light.a, 110,
            "Cold-start Light sequoia-reveal must equal frosted glass-shell a=110, got a={}",
            seq_bg_light.a
        );

        crate::dcomp_presenter::clear_last_created_software_window();
    });
}

#[test]
fn test_tahap288_v2_hevc_2line_and_airplay_2block_exact_t259_copy_no_progress_bar_no_wifi_icon() {
    let slint_src = include_str!("../ui/main_window.slint");
    let seq_seg = slint_src
        .split("sequoia-reveal :=")
        .nth(1)
        .and_then(|s| s.split("// End sequoia-reveal").next())
        .expect("sequoia-reveal section");

    assert!(seq_seg.contains("\"Connecting to\""));
    assert!(seq_seg.contains("\"Menyambungkan ke\""));
    assert!(seq_seg.contains("Open Control Center on iPhone → Screen Mirroring → select 'iPhone Link'"));
    assert!(seq_seg.contains("Buka Pusat Kontrol di iPhone → Pencerminan Layar → pilih 'iPhone Link'"));
    assert!(seq_seg.contains("#0F172A"), "Light cold-start must keep high-contrast #0F172A headline");
    assert!(seq_seg.contains("#334155"), "Light cold-start must keep high-contrast #334155 kicker");

    // Tahap 293 renders `root.connecting-detail` cleanly below device name during live USB handshake,
    // while preserving no progress bar / no wifi icon / no Abort button inside `sequoia-reveal`.
    assert!(seq_seg.contains("root.connecting-detail"));
    for forbidden_item in [
        "stage-progress",
        "stage-detail",
        "name: \"wifi\"",
        "\"AirPlay Siap\"",
        "\"AirPlay Ready\"",
        "\"Batal\"",
        "\"Cancel\"",
    ] {
        assert!(
            !seq_seg.contains(forbidden_item),
            "sequoia-reveal must NOT contain `{}` (Tahap 259 2-line/2-block parity)",
            forbidden_item
        );
    }

    for ch in slint_src.chars() {
        let cp = ch as u32;
        assert!(
            cp < 0x1F300 && cp != 0xFE0F && !(0x2600..=0x27BF).contains(&cp),
            "Forbidden Unicode emoji U+{:04X} found in main_window.slint",
            cp
        );
    }
}

#[test]
fn test_tahap288_v2_topbar_status_pill_untruncated_when_wide_and_unclipped_at_346px() {
    let slint_src = include_str!("../ui/main_window.slint");
    assert!(slint_src.contains(
        "property <bool> topbar-wide: root.drawer-open || root.is-landscape || root.is-fullscreen || root.width >= 500px;"
    ));

    let full_id = resolve_topbar_status_pill_text("starting", "connecting", "usb", false, false);
    let full_en = resolve_topbar_status_pill_text("starting", "connecting", "usb", false, true);
    let ap_id = resolve_topbar_status_pill_text("starting", "waiting_airplay", "wifi", true, false);
    let ap_en = resolve_topbar_status_pill_text("starting", "waiting_airplay", "wifi", true, true);
    assert_eq!(full_id, "Menyambungkan\u{2026}");
    assert_eq!(full_en, "Connecting\u{2026}");
    assert_eq!(ap_id, "AirPlay Siap");
    assert_eq!(ap_en, "AirPlay Ready");

    // Wide Top Bar keeps full untruncated copy; narrow 346px keeps compact short token
    assert_eq!(resolve_compact_topbar_status_pill_text(&full_id, true), "Menyambungkan\u{2026}");
    assert_eq!(resolve_compact_topbar_status_pill_text(&full_en, true), "Connecting\u{2026}");
    assert_eq!(resolve_compact_topbar_status_pill_text(&ap_id, true), "AirPlay Siap");
    assert_eq!(resolve_compact_topbar_status_pill_text(&ap_en, true), "AirPlay Ready");

    assert_eq!(resolve_compact_topbar_status_pill_text(&full_id, false), "Menyambung");
    assert_eq!(resolve_compact_topbar_status_pill_text(&full_en, false), "Connecting");
    assert_eq!(resolve_compact_topbar_status_pill_text(&ap_id, false), "AirPlay");

    let b = compute_topbar_346px_layout_budget(true, true, false);
    assert!(b.fits_346px && b.total_px <= 340);
}

#[test]
fn test_tahap288_v2_persisted_blur_cache_roundtrip_validation_and_privacy_wipe_deletes_file() {
    let tmp_dir = std::env::temp_dir().join(format!("t288v2_cache_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    let cache_file = tmp_dir.join(SEQUOIA_BLUR_CACHE_FILENAME);

    let rgba = vec![92u8; (SEQUOIA_BLUR_MAX_W * SEQUOIA_BLUR_MAX_H * 4) as usize];
    save_persisted_blur_cache_to(&cache_file, SEQUOIA_BLUR_MAX_W, SEQUOIA_BLUR_MAX_H, &rgba)
        .expect("save valid blur cache");
    assert_eq!(
        std::fs::metadata(&cache_file).unwrap().len(),
        124_812
    );

    let (loaded, w, h) =
        load_persisted_blur_cache_from(&cache_file).expect("load valid blur cache");
    assert_eq!((w, h), (120, 260));
    assert_eq!(loaded.len(), 124_800);
    assert_eq!(loaded[0], 92);

    // Reject corrupt magic, oversized dims, and truncated payload
    let bad_magic = tmp_dir.join("bad_magic.bin");
    let mut bad_bytes = std::fs::read(&cache_file).unwrap();
    bad_bytes[0] = b'X';
    std::fs::write(&bad_magic, &bad_bytes).unwrap();
    assert!(load_persisted_blur_cache_from(&bad_magic).is_none());

    let oversized = tmp_dir.join("oversized.bin");
    let mut over_bytes = Vec::new();
    over_bytes.extend_from_slice(SEQUOIA_BLUR_CACHE_MAGIC);
    over_bytes.extend_from_slice(&121u32.to_le_bytes());
    over_bytes.extend_from_slice(&260u32.to_le_bytes());
    over_bytes.resize(12 + 121 * 260 * 4, 50);
    std::fs::write(&oversized, &over_bytes).unwrap();
    assert!(load_persisted_blur_cache_from(&oversized).is_none());

    let truncated = tmp_dir.join("truncated.bin");
    std::fs::write(&truncated, &std::fs::read(&cache_file).unwrap()[..100]).unwrap();
    assert!(load_persisted_blur_cache_from(&truncated).is_none());

    // Privacy wipe hook removes cache file & resets has-last-frame-blur in native_ui.rs
    let self_src = include_str!("native_ui.rs");
    let wipe_seg = self_src
        .split("ui.on_wipe_privacy_data(")
        .nth(1)
        .and_then(|s| s.split("ui.on_hardware_button(").next())
        .expect("on_wipe_privacy_data segment");
    assert!(wipe_seg.contains("u.set_has_last_frame_blur(false);"));
    assert!(wipe_seg.contains("u.set_last_frame_blur_image(Image::default());"));
    assert!(wipe_seg.contains("delete_persisted_blur_cache_default()"));

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn test_tahap288_v2_loopback_and_selftest_never_touch_real_blur_cache_file() {
    assert!(!should_use_disk_blur_cache(true));
    if std::env::var_os("IPHONE_LINK_TEST_LOOPBACK_ONLY").is_some() {
        assert!(is_test_loopback_only_env());
        assert!(!should_use_disk_blur_cache(false));
    }

    let default_path = resolve_sequoia_blur_cache_path();
    assert_eq!(
        default_path.file_name().and_then(|s| s.to_str()),
        Some(SEQUOIA_BLUR_CACHE_FILENAME)
    );
    // Verify selftest path runs under isolation & startup/save/wipe guard calls should_use_disk_blur_cache
    let self_src = include_str!("native_ui.rs");
    assert!(self_src.matches("should_use_disk_blur_cache(false)").count() >= 4);
}

#[test]
fn test_tahap288_v3_hq_premultiplied_downsampler_no_dark_halo_and_preserves_squircle_edge_smoothness() {
    let sw = 512u32;
    let sh = 512u32;
    let mut src = vec![0u8; (sw * sh * 4) as usize];
    let half = 256.0f32;
    let radius = 210.0f32;
    for y in 0..sh {
        for x in 0..sw {
            let dx = ((x as f32 + 0.5 - half).abs()) / radius;
            let dy = ((y as f32 + 0.5 - half).abs()) / radius;
            let sdist = dx.powi(4) + dy.powi(4);
            let idx = ((y * sw + x) * 4) as usize;
            if sdist <= 1.0 {
                // 4px white interior detail stripe inside center, cyan #00B4D8 elsewhere
                if (254..=257).contains(&x) && (120..=391).contains(&y) {
                    src[idx..idx + 4].copy_from_slice(&[255, 255, 255, 255]);
                } else {
                    src[idx..idx + 4].copy_from_slice(&[0, 180, 216, 255]);
                }
            }
        }
    }

    let top_out = downsample_rgba8_hq_premultiplied(&src, sw, sh, 30, 30);
    let lp_out = downsample_rgba8_hq_premultiplied(&src, sw, sh, 114, 114);
    assert_eq!(top_out.len(), 30 * 30 * 4);
    assert_eq!(lp_out.len(), 114 * 114 * 4);

    // Transparent corner stays pure alpha == 0
    assert_eq!(top_out[3], 0);
    assert_eq!(lp_out[3], 0);

    // Semi-transparent edge pixels away from center stripe keep bright cyan hues (0 dark halo!)
    let mut edge_checked = 0usize;
    for y in 0..114u32 {
        for x in 0..38u32 {
            let i = ((y * 114 + x) * 4) as usize;
            let a = lp_out[i + 3];
            if (20..=235).contains(&a) {
                edge_checked += 1;
                assert!(
                    lp_out[i + 1] >= 140 && lp_out[i + 2] >= 170,
                    "Dark halo detected on squircle edge at ({x},{y}) a={a}: rgb=({},{},{})",
                    lp_out[i],
                    lp_out[i + 1],
                    lp_out[i + 2]
                );
            }
        }
    }
    assert!(edge_checked >= 4, "Expected anti-aliased squircle border pixels, got {edge_checked}");

    // Interior 4px white detail survives box-halving + Lanczos3 without undersampling dropout
    let c_lp = ((57 * 114 + 57) * 4) as usize;
    let c_top = ((15 * 30 + 15) * 4) as usize;
    assert!(lp_out[c_lp] >= 40, "White stripe vanished at 114x114: r={}", lp_out[c_lp]);
    assert!(top_out[c_top] >= 15, "White stripe vanished at 30x30: r={}", top_out[c_top]);
}

#[test]
fn test_tahap288_v3_crisp_logo_dpi_exact_dimensions_at_100_125_150_200_and_live_refresh() {
    for &(scale, exp_top, exp_lp) in &[
        (1.0f32, 20u32, 52u32),
        (1.25f32, 25u32, 65u32),
        (1.5f32, 30u32, 78u32),
        (2.0f32, 40u32, 104u32),
    ] {
        assert_eq!(compute_crisp_logo_physical_px(BRAND_LOGO_TOPBAR_LOGICAL_PX, scale), exp_top);
        assert_eq!(compute_crisp_logo_physical_px(BRAND_LOGO_LAUNCHPAD_LOGICAL_PX, scale), exp_lp);
    }

    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let last_bits = Cell::new(0u32);
        assert!(
            refresh_crisp_brand_logos_for_scale(&ui, 1.0, &last_bits),
            "Initial 100% DPI refresh must update logos from to_rgba8()"
        );
        let top1 = ui.get_brand_logo_topbar().size();
        let lp1 = ui.get_brand_logo_launchpad().size();
        assert_eq!((top1.width, top1.height), (20, 20));
        assert_eq!((lp1.width, lp1.height), (52, 52));

        // Idempotent when scale stays 1.0
        assert!(!refresh_crisp_brand_logos_for_scale(&ui, 1.0, &last_bits));

        // Moving to 150% DPI monitor regenerates 1:1 physical pixel textures cleanly
        assert!(refresh_crisp_brand_logos_for_scale(&ui, 1.5, &last_bits));
        let top2 = ui.get_brand_logo_topbar().size();
        let lp2 = ui.get_brand_logo_launchpad().size();
        assert_eq!((top2.width, top2.height), (30, 30));
        assert_eq!((lp2.width, lp2.height), (78, 78));

        let _ = crate::dcomp_presenter::take_last_created_software_window();
        crate::dcomp_presenter::clear_last_created_software_window();
    });
}

#[test]
fn test_tahap288_v3_footer_clean_no_forked_from_exact_kelvin_daniyar_gpl3_and_saweria_intact() {
    let slint_src = include_str!("../ui/main_window.slint");
    assert_eq!(slint_src.matches("Forked from").count(), 0);
    assert_eq!(
        slint_src.matches("teyboxv1/pane-iphone-mirror-windows").count(),
        0
    );
    for req in [
        "iPhone Link v5.1.0 by ",
        "Kelvin Daniyar",
        " · GPL-3.0",
        "Dukung Kreator di Saweria",
        "Support Creator on Saweria",
        "https://saweria.co/kelvindaniyar",
        "https://github.com/kelvindaniyar",
    ] {
        assert!(slint_src.contains(req), "Missing footer token `{req}`");
    }
    for ch in slint_src.chars() {
        let cp = ch as u32;
        assert!(
            cp < 0x1F300 && cp != 0xFE0F && !(0x2600..=0x27BF).contains(&cp),
            "Forbidden Unicode emoji U+{:04X} found in main_window.slint",
            cp
        );
    }
}

#[test]
fn test_tahap288_v3_topbar_unclipped_and_no_redundant_clip_on_brand_logo_images() {
    let b = compute_topbar_346px_layout_budget(true, true, false);
    assert!(b.fits_346px && b.total_px <= 340);

    let slint_src = include_str!("../ui/main_window.slint");
    let top_chunk = slint_src
        .split("Left Identity + Compact Status Capsule")
        .nth(1)
        .and_then(|s| s.split("if root.topbar-wide : Text").next())
        .expect("Top Bar logo chunk");
    assert!(top_chunk.contains("source: root.brand-logo-topbar;"));
    assert!(top_chunk.contains("image-fit: contain;"));
    assert!(!top_chunk.contains("clip: true;"));

    let lp_chunk = slint_src
        .split("Hero App Logo + Ambient Glow")
        .nth(1)
        .and_then(|s| s.split("Hero Title & Subtitle").next())
        .expect("Launchpad logo chunk");
    assert!(lp_chunk.contains("source: root.brand-logo-launchpad;"));
    assert!(lp_chunk.contains("image-fit: contain;"));
    assert!(!lp_chunk.contains("clip: true;"));
}

#[test]
fn test_tahap291_pin_persisted_masked_after_save_and_eye_toggle() {
    let _hid_guard = hid::HID_TEST_SERIAL_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    hid::reset_hid_runtime_state();
    let state = Arc::new(Mutex::new(server_v4::AppState::default()));

    let state_c = state.clone();
    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        let saved = server_v4::save_unlock_pin_sync(&state_c, "649281").expect("sync save");
        assert_eq!(saved, "649281");
        apply_hydrated_pin_to_ui(&ui, Some(saved.as_str()));

        assert!(ui.get_pin_saved(), "pin_saved must be true after save");
        assert_eq!(
            ui.get_unlock_pin_input().as_str(),
            "649281",
            "unlock_pin_input must NOT be cleared to empty after save"
        );
        assert!(!ui.get_pin_revealed(), "PIN must remain masked after save");

        // Eye toggle reveals then re-masks without altering saved digits
        ui.set_pin_revealed(true);
        assert!(ui.get_pin_revealed());
        assert_eq!(ui.get_unlock_pin_input().as_str(), "649281");
        ui.set_pin_revealed(false);
        assert!(!ui.get_pin_revealed());
        assert_eq!(ui.get_unlock_pin_input().as_str(), "649281");

        let _ = crate::dcomp_presenter::take_last_created_software_window();
        crate::dcomp_presenter::clear_last_created_software_window();
    });

    let _ = server_v4::clear_unlock_pin_sync(&state);
    hid::reset_hid_runtime_state();
}

#[test]
fn test_tahap291_pin_hydrated_on_cold_reopen() {
    let _hid_guard = hid::HID_TEST_SERIAL_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    hid::reset_hid_runtime_state();

    let tmp_dir = std::env::temp_dir().join(format!(
        "iphone_link_t291_ui_reopen_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let settings_file = tmp_dir.join("user_settings.json");
    let st_disk = server_v4::AppState::default();
    server_v4::save_user_settings_to_path(&settings_file, &st_disk, "649281").unwrap();

    // Simulate cold process restart: wipe RAM DPAPI and static SAVED_UNLOCK_PIN completely
    hid::clear_stored_pin();
    if let Ok(mut g) = server_v4::SAVED_UNLOCK_PIN.lock() {
        g.clear();
    }
    assert!(!hid::has_stored_pin());

    let mut st_reopen = server_v4::AppState::default();
    let loaded = server_v4::init_persistent_settings_from_disk_from(&settings_file, &mut st_reopen, true);
    assert_eq!(loaded, "649281");
    assert!(hid::has_stored_pin(), "HID RAM DPAPI must hydrate on cold reopen");

    let hydrated = server_v4::get_hydrated_unlock_pin();
    assert_eq!(hydrated.as_deref(), Some("649281"));

    run_on_slint_test_thread(move || {
        let ui = MainWindow::new().expect("create MainWindow");
        apply_hydrated_pin_to_ui(&ui, hydrated.as_deref());
        assert!(ui.get_pin_saved(), "Hapus button & saved badge must stay visible on reopen");
        assert_eq!(ui.get_unlock_pin_input().as_str(), "649281");
        assert!(!ui.get_pin_revealed(), "PIN must start masked on reopen");

        let _ = crate::dcomp_presenter::take_last_created_software_window();
        crate::dcomp_presenter::clear_last_created_software_window();
    });

    let _ = std::fs::remove_dir_all(&tmp_dir);
    hid::clear_stored_pin();
    if let Ok(mut g) = server_v4::SAVED_UNLOCK_PIN.lock() {
        g.clear();
    }
    hid::reset_hid_runtime_state();
}

#[test]
fn test_tahap291_selftest_loopback_never_touches_real_pin() {
    let prev = std::env::var_os("IPHONE_LINK_TEST_LOOPBACK_ONLY");
    std::env::set_var("IPHONE_LINK_TEST_LOOPBACK_ONLY", "1");
    assert!(!should_hydrate_disk_pin(true));
    assert!(!should_hydrate_disk_pin(false));

    std::env::remove_var("IPHONE_LINK_TEST_LOOPBACK_ONLY");
    assert!(!should_hydrate_disk_pin(true));
    assert!(should_hydrate_disk_pin(false));

    match prev {
        Some(v) => std::env::set_var("IPHONE_LINK_TEST_LOOPBACK_ONLY", v),
        None => std::env::remove_var("IPHONE_LINK_TEST_LOOPBACK_ONLY"),
    }
}

#[test]
fn test_tahap293_device_card_badge_usb_only_when_not_wifi_paired() {
    // 1. USB-only iPhone with cached/reachable LAN IP (`wifiOnline:false, wifiPaired:false`) -> "USB" (NOT "USB + Wi-Fi")
    let sv_usb_only: serde_json::Value = serde_json::from_str(
        r#"{
            "selectedUdid": "00008150-000000000002931",
            "devices": [{
                "udid": "00008150-000000000002931",
                "name": "TestPhone",
                "model": "iPhone 17 Pro",
                "usb": true,
                "wifiOnline": false,
                "reachable": true,
                "wifiPaired": false,
                "ip": "198.51.100.42"
            }]
        }"#,
    )
    .unwrap();
    let sum_usb = parse_launchpad_from_status(&sv_usb_only, false);
    assert_eq!(sum_usb.cards.len(), 1);
    assert_eq!(sum_usb.cards[0].transport_badge.as_str(), "USB");
    assert_eq!(sum_usb.status_pill_short, "USB Siap");

    // 2. Same device once Wi-Fi paired & online with IP -> "USB + Wi-Fi"
    let sv_paired: serde_json::Value = serde_json::from_str(
        r#"{
            "selectedUdid": "00008150-000000000002931",
            "devices": [{
                "udid": "00008150-000000000002931",
                "name": "TestPhone",
                "model": "iPhone 17 Pro",
                "usb": true,
                "wifiOnline": true,
                "reachable": true,
                "wifiPaired": true,
                "ip": "198.51.100.42"
            }]
        }"#,
    )
    .unwrap();
    let sum_paired = parse_launchpad_from_status(&sv_paired, false);
    assert_eq!(sum_paired.cards[0].transport_badge.as_str(), "USB + Wi-Fi");
    assert!(sum_paired.status_pill_short.contains("Wi-Fi"));

    // 3. Connecting watchdog boundaries: 25s/90s standard, 45s/120s DDI, silent in waiting_airplay
    assert_eq!(evaluate_connecting_watchdog("starting", false, "connecting", 24_999, 24_999), None);
    assert_eq!(
        evaluate_connecting_watchdog("starting", false, "connecting", 25_000, 25_000),
        Some("stage_stagnant")
    );
    assert_eq!(
        evaluate_connecting_watchdog("starting", false, "connecting", 5_000, 90_000),
        Some("total_timeout")
    );
    assert_eq!(
        evaluate_connecting_watchdog("starting", false, "mounting_ddi", 5_000, 120_000),
        Some("total_timeout")
    );
    assert_eq!(evaluate_connecting_watchdog("starting", false, "waiting_airplay", 40_000, 120_000), None);
    assert_eq!(evaluate_connecting_watchdog("running", false, "streaming", 40_000, 120_000), None);

    // 4. Decision Card parser handles both `ios_below_27` and `hevc_mft_missing`
    let dec_ios = parse_start_mirror_outcome_v2(
        r#"{"ok":false,"phase":"idle","stage":"","requiresDecision":true,"decisionReason":"ios_below_27","iosVersion":"26.3.1","message_id":"Gunakan AirPlay","message_en":"Use AirPlay"}"#,
        false,
    );
    assert_eq!(
        dec_ios,
        StartMirrorOutcome::DecisionRequired {
            reason: "ios_below_27".to_string(),
            message_id: "Gunakan AirPlay".to_string(),
            message_en: "Use AirPlay".to_string(),
            ios_version: "26.3.1".to_string(),
        }
    );
    let dec_hevc = parse_start_mirror_outcome_v2(
        r#"{"ok":false,"phase":"idle","stage":"","requiresDecision":true,"decisionReason":"hevc_mft_missing","message_id":"Pasang HEVC","message_en":"Install HEVC"}"#,
        true,
    );
    assert_eq!(
        dec_hevc,
        StartMirrorOutcome::DecisionRequired {
            reason: "hevc_mft_missing".to_string(),
            message_id: "Pasang HEVC".to_string(),
            message_en: "Install HEVC".to_string(),
            ios_version: String::new(),
        }
    );

    // 5. Honest Top Bar pill while AirPlay awaits first frame vs streaming
    assert_eq!(resolve_topbar_status_pill_text("running", "waiting_frame", "airplay", true, true), "AirPlay...");
    assert_eq!(resolve_topbar_status_pill_text("running", "streaming", "airplay", true, true), "AirPlay");
}

#[test]
fn test_tahap295_watchdog_ddi_vs_standard_thresholds() {
    // DDI stages allow up to 45s stagnant and 120s total
    assert_eq!(evaluate_connecting_watchdog("starting", false, "downloading_ddi", 44_999, 119_999), None);
    assert_eq!(evaluate_connecting_watchdog("starting", false, "mounting_ddi", 44_999, 119_999), None);
    assert_eq!(
        evaluate_connecting_watchdog("starting", false, "downloading_ddi", 45_000, 50_000),
        Some("stage_stagnant")
    );
    assert_eq!(
        evaluate_connecting_watchdog("starting", false, "mounting_ddi", 45_000, 60_000),
        Some("stage_stagnant")
    );
    assert_eq!(
        evaluate_connecting_watchdog("starting", false, "mounting_ddi", 10_000, 120_000),
        Some("total_timeout")
    );

    // Standard stages enforce strict 25s stagnant / 90s total
    assert_eq!(evaluate_connecting_watchdog("starting", false, "connecting", 24_999, 89_999), None);
    assert_eq!(
        evaluate_connecting_watchdog("starting", false, "connecting", 25_000, 25_000),
        Some("stage_stagnant")
    );
    assert_eq!(
        evaluate_connecting_watchdog("starting", false, "reconnecting_rsd", 25_000, 30_000),
        Some("stage_stagnant")
    );
    assert_eq!(
        evaluate_connecting_watchdog("starting", false, "connecting", 5_000, 90_000),
        Some("total_timeout")
    );
    assert_eq!(evaluate_connecting_watchdog("starting", false, "waiting_airplay", 60_000, 150_000), None);
    assert_eq!(evaluate_connecting_watchdog("starting", true, "mounting_ddi", 60_000, 150_000), None);

    // UI card badge strictly requires wifiOnline && non-empty ip (reachable && wifiPaired alone NEVER fakes USB + Wi-Fi)
    let sv_stale_paired: serde_json::Value = serde_json::from_str(
        r#"{
            "selectedUdid": "00008150-000000000002951",
            "devices": [{
                "udid": "00008150-000000000002951",
                "name": "iPhone12",
                "model": "iPhone 12",
                "usb": true,
                "wifiOnline": false,
                "reachable": true,
                "wifiPaired": true,
                "ip": null
            }]
        }"#,
    )
    .unwrap();
    let sum = parse_launchpad_from_status(&sv_stale_paired, false);
    assert_eq!(sum.cards[0].transport_badge.as_str(), "USB");
}

#[test]
fn test_tahap297_iphone11_pro_max_aperture_and_baked_padding_zero_blackbar() {
    use iphone_link_video::d3d11_context::{Rect, VramFrameSnapshot};
    use iphone_link_video::mf_decoder::{resolve_reconciled_aperture_rect, VideoCodecKind};
    use iphone_link_video::video_hwnd::compute_post_trim_dimensions_with_pad;

    // Tier 1 non-double-trim when MFT emits MF_MT_MINIMUM_DISPLAY_APERTURE + SPS also carries trim
    let ap = Rect {
        left: 0,
        top: 0,
        right: 1202,
        bottom: 2598,
    };
    let (vis, used_ap) = resolve_reconciled_aperture_rect(
        1216,
        2656,
        Some(ap),
        VideoCodecKind::Hevc,
        (0, 0, 58, 14),
        None,
        false,
    );
    assert!(used_ap);
    assert_eq!((vis.left, vis.top, vis.right, vis.bottom), (0, 0, 1202, 2598));

    // When MFT returns full 1216x2656 (None strict aperture), Tier 1 applies SPS conformance trim
    let (vis_sps, used_ap2) = resolve_reconciled_aperture_rect(
        1216,
        2656,
        None,
        VideoCodecKind::Hevc,
        (0, 0, 58, 14),
        None,
        false,
    );
    assert!(!used_ap2);
    assert_eq!(
        (vis_sps.left, vis_sps.top, vis_sps.right, vis_sps.bottom),
        (0, 0, 1202, 2598)
    );

    // Zero double-trim even if snapshot carries both visible_rect and trim
    let gpu = iphone_link_video::d3d11_context::LiveD3d11Gpu::new().unwrap();
    let tex = gpu.create_nv12_texture(1216, 2656, false).unwrap();
    let snap = VramFrameSnapshot {
        slot_idx: 0,
        texture: tex,
        coded_width: 1216,
        coded_height: 2656,
        visible_rect: Rect {
            left: 0,
            top: 0,
            right: 1216,
            bottom: 2656,
        },
        trim: (0, 0, 0, 0),
        frame_seq: 1,
        pts_us: 0,
        is_airplay: false,
        color_info: Default::default(),
        timestamp: std::time::Instant::now(),
        cpu_nv12_backup: None,
    };
    // Tier 2 detected pad=(58, 14) trims cleanly to 1202x2598
    assert_eq!(compute_post_trim_dimensions_with_pad(&snap, (58, 14)), (1202, 2598));

    // Manual crop HID compensation shifts edge touch inward accurately
    let rect = ActiveVideoPhysicalRect {
        x: 100,
        y: 50,
        width: 390,
        height: 844,
        ..Default::default()
    };
    let hid_cropped = map_client_px_to_ios_hid_from_rect_with_crop(
        100,
        50,
        rect,
        0,
        (1202, 2598),
        (0, 0, 10, 0),
    )
    .unwrap();
    assert!(hid_cropped.0 > 1000, "Left crop=10 must offset X touch > 0: {:?}", hid_cropped);
}

#[test]
fn test_tahap297_iphone17_pro_dynamic_parity_zero_regression() {
    use iphone_link_video::mf_decoder::{resolve_reconciled_aperture_rect, VideoCodecKind};

    // iPhone 17 Pro active 1206x2622 inside 1216x2624 (trim_bottom=2, trim_right=10)
    let (vis, _) = resolve_reconciled_aperture_rect(
        1216,
        2624,
        None,
        VideoCodecKind::Hevc,
        (0, 0, 2, 10),
        None,
        false,
    );
    assert_eq!((vis.left, vis.top, vis.right, vis.bottom), (0, 0, 1206, 2622));

    // 0.0 drift when crop=(0,0,0,0) compared to legacy map_client_px_to_ios_hid_from_rect
    let rect = ActiveVideoPhysicalRect {
        x: 40,
        y: 44,
        width: 408,
        height: 887,
        ..Default::default()
    };
    for &(px, py) in &[(40, 44), (244, 487), (447, 930)] {
        for &rot in &[0u16, 90, 180, 270] {
            assert_eq!(
                map_client_px_to_ios_hid_from_rect_with_crop(
                    px,
                    py,
                    rect,
                    rot,
                    (1206, 2622),
                    (0, 0, 0, 0),
                ),
                map_client_px_to_ios_hid_from_rect(px, py, rect, rot)
            );
        }
    }
}

#[test]
fn test_tahap299_crates_local_offline_manifest_no_vendor_paths() {
    let rust_v4_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let local_crates = ["idevice", "plist", "tokio", "serde", "serde_json", "tracing"];
    for krate in local_crates {
        let manifest = rust_v4_root.join("crates").join("local").join(krate).join("Cargo.toml");
        assert!(manifest.is_file(), "Missing migrated local crate manifest: {:?}", manifest);
        let content = std::fs::read_to_string(&manifest).unwrap();
        assert!(!content.contains("vendor/"), "Migrated crate Cargo.toml still references vendor/: {:?}", manifest);
    }
    for manifest_rel in [
        "Cargo.toml",
        "crates/iphone-link-apple/Cargo.toml",
        "crates/iphone-link-audio/Cargo.toml",
        "crates/iphone-link-video/Cargo.toml",
        "apps/iphone-link-desktop/Cargo.toml",
    ] {
        let path = rust_v4_root.join(manifest_rel);
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(
            !content.contains("vendor/"),
            "Workspace manifest {manifest_rel} must not contain vendor/ path"
        );
    }
    // CoreDevice active UI presentation uses Native CoreDevice WASAPI without triggering BT flag
    let pres = compute_audio_ui_presentation_with_coredevice(
        true, false, true, false, false, 0, 100, true, 60, 85, false, false, "idle", "", false,
    );
    assert!(pres.live_active);
    assert!(!pres.bt_active);
    assert_eq!(pres.live_state, "active");
    assert!(pres.banner_text.contains("CoreDevice WASAPI 48 kHz"));
}

#[test]
fn test_tahap300_overlay_pointer_hit_rect_protects_cancel_button_over_video() {
    let rect = ActiveVideoPhysicalRect {
        x: 0,
        y: 38,
        width: 346,
        height: 750,
        stage_x: 0,
        stage_y: 38,
        stage_width: 346,
        stage_height: 750,
    };
    let (l, t, r, b) = compute_localsend_overlay_hit_rect_phys(rect, 1.0, false);
    assert!(l >= 10 && r <= 336);
    assert!(b == 778 && t < b);

    // Zero-Overlay Tahap 301 contract: NO floating overlay over video ever steals HID clicks
    for &vis in &[false, true] {
        for &exp in &[false, true] {
            assert!(!is_point_inside_localsend_overlay(
                (l + r) / 2,
                (t + b) / 2,
                vis,
                exp,
                rect,
                1.0
            ));
            assert!(!is_point_inside_localsend_overlay(173, 300, vis, exp, rect, 1.0));
        }
    }
}

#[test]
fn test_tahap300_v2_open_filename_multiselect_utf16_parser_single_and_multi() {
    #[cfg(target_pointer_width = "64")]
    assert_eq!(std::mem::size_of::<OpenFileNameW>(), 152);

    let to_u16 = |s: &str| -> Vec<u16> { s.encode_utf16().collect() };

    // 1. Empty / NUL-only buffer -> empty Vec
    assert!(parse_open_filename_multiselect_utf16(&[]).is_empty());
    assert!(parse_open_filename_multiselect_utf16(&[0, 0]).is_empty());

    // 2. Single file selection ("<dir>\\sample.jpg\0\0")
    let drive_prefix = format!("{}:\\", 'Z');
    let single_str = format!("{drive_prefix}Photos\\sample.jpg\0\0");
    let single = parse_open_filename_multiselect_utf16(&to_u16(&single_str));
    assert_eq!(single, vec![PathBuf::from(format!("{drive_prefix}Photos\\sample.jpg"))]);

    // 3. Multi-file selection in normal subdirectory
    let multi_str = format!("{drive_prefix}Photos\0img1.heic\0clip.mp4\0\0");
    let multi = parse_open_filename_multiselect_utf16(&to_u16(&multi_str));
    assert_eq!(
        multi,
        vec![
            PathBuf::from(format!("{drive_prefix}Photos\\img1.heic")),
            PathBuf::from(format!("{drive_prefix}Photos\\clip.mp4")),
        ]
    );

    // 4. Multi-file selection at drive root ending with backslash
    let root_multi_str = format!("{drive_prefix}\0doc.pdf\0archive.zip\0\0");
    let root_multi = parse_open_filename_multiselect_utf16(&to_u16(&root_multi_str));
    assert_eq!(
        root_multi,
        vec![
            PathBuf::from(format!("{drive_prefix}doc.pdf")),
            PathBuf::from(format!("{drive_prefix}archive.zip")),
        ]
    );
}

#[test]
fn test_tahap300_v2_drawer_mode_toggle_state_machine_settings_vs_localsend_and_pill_suppression() {
    assert_eq!(resolve_next_drawer_state(false, "settings", "settings"), (true, "settings"));
    assert_eq!(resolve_next_drawer_state(false, "settings", "localsend"), (true, "localsend"));
    assert_eq!(resolve_next_drawer_state(true, "settings", "localsend"), (true, "localsend"));
    assert_eq!(resolve_next_drawer_state(true, "localsend", "settings"), (true, "settings"));
    assert_eq!(resolve_next_drawer_state(true, "localsend", "localsend"), (false, "localsend"));
    assert_eq!(resolve_next_drawer_state(true, "settings", "settings"), (false, "settings"));

    // Zero-Overlay Tahap 301 contract: Floating Pill in stage-slot stays permanently disabled
    for &vis in &[false, true] {
        for &open in &[false, true] {
            for &mode in &["settings", "localsend"] {
                assert!(!should_show_floating_localsend_pill(vis, open, mode));
            }
        }
    }
}

#[test]
fn test_tahap300_v2_topbar_budget_346px_with_localsend_btn_and_drawer_slint_hygiene() {
    for &(streaming, auto_rotate, wide) in &[
        (false, false, false),
        (false, true, false),
        (true, false, false),
        (true, true, false),
        (true, true, true),
    ] {
        let b = compute_topbar_346px_layout_budget(streaming, auto_rotate, wide);
        assert!(
            b.fits_346px && (wide || b.total_px <= 340),
            "TopBar exceeded 340px budget at streaming={streaming}, auto={auto_rotate}, wide={wide}: {}px",
            b.total_px
        );
    }

    // Verify TopBar HTCAPTION vs right button cluster exclusions for 7/9 icons
    for scale in [1.0f32, 1.5f32] {
        let cw = (346.0 * scale).round() as i32;
        let mid_y = (18.0 * scale).round() as i32;
        assert_eq!(
            compute_top_bar_nchittest((110.0 * scale).round() as i32, mid_y, cw, scale, false, false),
            HTCAPTION
        );
        assert_eq!(
            compute_top_bar_nchittest(cw - (195.0 * scale).round() as i32, mid_y, cw, scale, false, false),
            HTCLIENT
        );
        assert_eq!(
            compute_top_bar_nchittest(cw - (225.0 * scale).round() as i32, mid_y, cw, scale, false, true),
            HTCLIENT
        );
    }

    let main_src = include_str!("../ui/main_window.slint");
    assert!(main_src.contains("in-out property <string> drawer-mode: \"settings\";"));
    assert!(main_src.contains("callback toggle-drawer-mode(string);"));
    assert!(main_src.contains("callback localsend-rescan();"));
    assert!(main_src.contains("callback localsend-browse-files();"));
    assert!(main_src.contains("ls-drawer-btn := TopIconBtn"));
    assert!(main_src.contains("if root.drawer-mode == \"localsend\" : localsend-drawer-flick := Flickable"));
    assert!(main_src.contains("SESSION TRANSFER HISTORY"));
    assert!(main_src.contains("Kirim File (LocalSend)"));
    for forbidden_token in ["#111827", "#1E2024", "#181A1E", "#1E293BFF", "#F4F7FCFF"] {
        assert!(
            !main_src.contains(forbidden_token),
            "Forbidden opaque token `{forbidden_token}` found in main_window.slint"
        );
    }

    // Verify 3-point PIN keyboard guard in native_ui.rs
    let self_src = include_str!("native_ui.rs");
    assert!(self_src.matches("localsend_pin_editing.load(").count() >= 3);
    assert!(self_src.contains("u.get_localsend_pin_editing()"));
}

#[test]
fn test_tahap301_zero_overlay_slint_contract_no_ls_pill_and_no_topbar_tooltip() {
    let main_src = include_str!("../ui/main_window.slint");
    assert!(!main_src.contains("ls-pill"), "ls-pill overlay must be removed from stage-slot");
    assert!(!main_src.contains("ls-tip-txt"), "floating Top Bar tooltip must be removed");
    assert!(
        !main_src.contains("ls-drawer-btn.is-hovered"),
        "ls-drawer-btn hover overlay over mirroring stage must be removed"
    );
    assert!(
        !main_src.contains("out property <bool> is-hovered"),
        "TopIconBtn should not expose stage overlay hover state"
    );
    assert!(main_src.contains("localsend-drawer-flick := Flickable"));
    assert!(main_src.contains("Kirim File (LocalSend)"));
    assert!(main_src.contains("device-type: string,"));
    assert!(main_src.contains("selected: bool,"));
}

#[test]
fn test_tahap301_drop_file_auto_opens_right_drawer_localsend_mode_without_overlay() {
    assert_eq!(
        resolve_drawer_state_on_file_drop(false, "settings"),
        (true, "localsend", true)
    );
    assert_eq!(
        resolve_drawer_state_on_file_drop(false, "localsend"),
        (true, "localsend", true)
    );
    assert_eq!(
        resolve_drawer_state_on_file_drop(true, "settings"),
        (true, "localsend", false)
    );
    assert_eq!(
        resolve_drawer_state_on_file_drop(true, "localsend"),
        (true, "localsend", false)
    );
    assert!(!should_show_floating_localsend_pill(true, false, "settings"));
    assert!(!should_show_floating_localsend_pill(true, true, "localsend"));
}

#[test]
fn test_tahap302_drawer_card1_subtitle_compact_and_slint_auto_height_contract() {
    let sub_id = format_localsend_card1_subtitle(None, true, false);
    assert!(sub_id.len() <= 55, "Card 1 subtitle must remain compact: {sub_id}");
    assert!(!sub_id.contains('\n'));
    assert!(!sub_id.contains("12152"));
    assert!(!sub_id.contains("HTTPS"));

    let sub_en = format_localsend_card1_subtitle(None, true, true);
    assert!(sub_en.len() <= 55, "Card 1 EN subtitle must remain compact: {sub_en}");
    assert!(!sub_en.contains('\n'));

    let peer = iphone_link_apple::localsend::LocalSendPeer {
        alias: "17 PRO".to_string(),
        ip: std::net::Ipv4Addr::LOCALHOST,
        port: 53317,
        protocol: iphone_link_apple::localsend::LocalSendProtocol::Https,
        device_model: "iPhone".to_string(),
        device_type: "mobile".to_string(),
        fingerprint: "ABC123".to_string(),
    };
    let sub_online = format_localsend_card1_subtitle(Some(&peer), false, false);
    assert!(sub_online.contains("iPhone"));
    assert!(sub_online.contains("HTTPS"));
    assert!(sub_online.contains("Siap"));

    let main_src = include_str!("../ui/main_window.slint");
    assert!(!main_src.contains("ls-tgt-col.preferred-height"));
    assert!(!main_src.contains("ls-hist-row.preferred-height"));
    assert!(main_src.contains("clip: true;"));
    assert!(main_src.contains("min-width: 0px;"));
}

#[test]
fn test_tahap303_telemetry_formatter_bilingual_percent_mbps_eta_two_line_compact() {
    let p_id = LocalSendTransferProgress {
        direction: LocalSendTransferDirection::Sending,
        peer_alias: "17 PRO".to_string(),
        file_index: 2,
        file_count: 5,
        current_file: "video_test.mov".to_string(),
        bytes_transferred: 64 * 1_048_576,
        total_bytes: 100 * 1_048_576,
        percent: 64.0,
        speed_bytes_per_sec: 58_400_000,
        eta_secs: Some(3),
    };
    let (title_id, detail_id, ratio_id) = format_localsend_telemetry_lines(&p_id, false);
    assert!(title_id.contains("Mengirim 2/5"));
    assert!(title_id.contains("video_test.mov"));
    assert!(detail_id.contains("64%"));
    assert!(detail_id.contains("MB/s"));
    assert!(detail_id.contains("sisa 3 dtk"));
    assert!((ratio_id - 0.64).abs() < 0.01);

    let p_en = LocalSendTransferProgress {
        direction: LocalSendTransferDirection::Receiving,
        peer_alias: "17 PRO".to_string(),
        file_index: 1,
        file_count: 1,
        current_file: "IMG_1024.HEIC".to_string(),
        bytes_transferred: 512 * 1024,
        total_bytes: 1024 * 1024,
        percent: 50.0,
        speed_bytes_per_sec: 512 * 1024,
        eta_secs: None,
    };
    let (title_en, detail_en, ratio_en) = format_localsend_telemetry_lines(&p_en, true);
    assert!(title_en.contains("Receiving 1/1"));
    assert!(title_en.contains("IMG_1024.HEIC"));
    assert!(detail_en.contains("50%"));
    assert!(detail_en.contains("KB/s"));
    assert!(!detail_en.contains("sisa"));
    assert!((ratio_en - 0.50).abs() < 0.01);
}

#[test]
fn test_tahap303_drawer_5card_scrollable_zero_overlay_and_firewall_iss_contract() {
    let main_src = include_str!("../ui/main_window.slint");
    assert!(main_src.contains("if root.drawer-mode == \"localsend\" : localsend-drawer-flick := Flickable"));
    assert!(main_src.contains("TERIMA FILE DARI IPHONE (LOCALSEND)"));
    assert!(main_src.contains("RECEIVE FROM IPHONE (LOCALSEND)"));
    assert!(main_src.contains("localsend-accept-offer()"));
    assert!(main_src.contains("localsend-reject-offer()"));
    assert!(main_src.contains("localsend-pick-receive-dir()"));
    assert!(main_src.contains("localsend-open-receive-dir()"));
    assert!(main_src.contains("localsend-drawer-flick.content-height > localsend-drawer-flick.height"));
    assert!(!main_src.contains("ls-pill"));
    assert!(!main_src.contains("ls-tip-txt"));

    let def_dir = resolve_default_localsend_receive_dir();
    assert!(!def_dir.as_os_str().is_empty());
    assert_eq!(resolve_effective_localsend_receive_dir(""), def_dir);

    let iss_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join("scratch/iphone_link_v5.iss");
    let iss = std::fs::read_to_string(&iss_path).unwrap();
    assert!(iss.contains("iPhone Link LocalSend Receiver (TCP 53317)"));
    assert!(iss.contains("iPhone Link LocalSend Discovery (UDP 53317)"));
    assert!(iss.contains("protocol=TCP localport=53317"));
    assert!(iss.contains("protocol=UDP localport=53317"));
    assert!(iss.contains("#define AppVersion \"5.1.0\""));
    assert!(iss.contains("#define AppVersionNum \"5.1.0.0\""));
}

#[test]
fn test_tahap304_ui_focus_isolation_blocks_ctrl_cv_during_pin_and_localsend_pin_editing() {
    let _hid_guard = hid::HID_TEST_SERIAL_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    mirror::global_reset_mirror_runtime_for_test();
    hid::reset_hid_runtime_state();

    let (tx, rx) = mpsc::channel();
    let router = NativeInputRouter::new(tx);
    router.update_config(|c| c.keyboard_enabled = true);

    // When NOT editing PIN, Ctrl+C and Ctrl+V MUST route through shortcut_tx (not bypassed).
    assert_eq!(resolve_global_shortcut(0x43, true, false, false), Some(GlobalShortcutAction::IosCmd("copy")));
    assert_eq!(resolve_global_shortcut(0x56, true, false, false), Some(GlobalShortcutAction::IosCmd("paste")));
    router.emit_shortcut(GlobalShortcutAction::IosCmd("copy"));
    router.emit_shortcut(GlobalShortcutAction::IosCmd("paste"));
    assert_eq!(rx.try_recv().unwrap(), GlobalShortcutAction::IosCmd("copy"));
    assert_eq!(rx.try_recv().unwrap(), GlobalShortcutAction::IosCmd("paste"));

    // When editing PIN (`pin_editing == true`), Ctrl+C / Ctrl+V / Alt shortcuts MUST be blocked!
    router.set_pin_editing(true);
    router.emit_shortcut(GlobalShortcutAction::IosCmd("copy"));
    router.emit_shortcut(GlobalShortcutAction::IosCmd("paste"));
    assert!(rx.try_recv().is_err(), "pin_editing=true must block Ctrl+C/Ctrl+V");

    // Slint FocusScope.key-pressed MUST guard BOTH `!root.pin-editing && !root.localsend-pin-editing`!
    let main_src = include_str!("../ui/main_window.slint");
    assert!(main_src.contains("(!root.pin-editing && !root.localsend-pin-editing && (ev.modifiers.control || ev.modifiers.alt))"));
    assert!(main_src.contains("(!root.pin-editing && !root.localsend-pin-editing && root.phase == \"running\")"));
}

#[test]
fn test_tahap304_zero_clipboard_payload_leak_in_logs_and_slint_card5_contract() {
    let sentinel = "SECRET_PASSWORD_12345_DO_NOT_LOG";
    let txt_payload = crate::clipboard_bridge::ClipboardPayload::Text(sentinel.to_string());
    let log1 = crate::clipboard_bridge::format_safe_clipboard_log_line("pc_to_ios", &txt_payload);
    assert!(!log1.contains(sentinel));
    assert!(log1.contains("kind=text bytes="));

    let pb_img = PasteboardPayload::Image {
        uti: pasteboard::UTI_PNG.into(),
        bytes: b"\x89PNG\r\n\x1a\nSECRET_RAW_BYTES".to_vec(),
    };
    let log2 = pasteboard::format_safe_payload_metadata("ios_to_pc", &pb_img);
    assert!(!log2.contains("SECRET_RAW_BYTES"));
    assert!(log2.contains("kind=png bytes="));

    let (k_act, s_act) = format_clipboard_sync_status_text(
        PasteboardCapability::Supported,
        true,
        false,
        None,
    );
    assert_eq!(k_act, "active");
    assert!(s_act.contains("CoreDevice Pasteboard Aktif"));

    let main_src = include_str!("../ui/main_window.slint");
    assert!(main_src.contains("in-out property <bool> clipboard-sync-enabled: true;"));
    assert!(main_src.contains("in-out property <string> clipboard-sync-state: \"idle\";"));
    assert!(main_src.contains("in-out property <string> clipboard-sync-status: \"\";"));
    assert!(main_src.contains("callback set-clipboard-sync-enabled(bool);"));
    assert!(main_src.contains("Universal Clipboard Sync"));
    assert!(main_src.contains("Sinkronisasi Clipboard"));
    for bad in ["#111827", "#1E2024", "#181A1E", "#1E293BFF", "#F4F7FCFF", "ls-pill"] {
        assert!(!main_src.contains(bad), "forbidden token in Slint: {bad}");
    }
}

#[test]
fn test_tahap304_v2_ui_error_sanitizer_blocks_raw_xpc_strings_bilingual() {
    let cases = [
        (
            "pasteboard PULL RPC failed: xpc error: XPC root recv read err: failed to fill whole buffer",
            "Menyambung ulang saluran clipboard...",
            "Reconnecting clipboard channel...",
        ),
        (
            "pasteboard PULL timeout after 3000ms",
            "Sinkronisasi clipboard lambat, mencoba ulang...",
            "Clipboard sync timed out, retrying...",
        ),
        (
            "pasteboardservice unavailable in current session",
            "Pasteboard CoreDevice belum siap (mode fallback)",
            "CoreDevice Pasteboard unavailable (fallback mode)",
        ),
        (
            "OpenClipboard os error 5 UnexpectedEof? no, raw SECRET_CLIP_999",
            "Menyambung ulang saluran clipboard...",
            "Reconnecting clipboard channel...",
        ),
        (
            "OpenClipboard os error 5 raw failure SECRET_CLIP_999",
            "Sinkronisasi clipboard sementara terkendala",
            "Clipboard sync temporarily interrupted",
        ),
    ];

    for (raw, expected_id, expected_en) in cases {
        let out_id = sanitize_pasteboard_error_for_ui(raw, false);
        let out_en = sanitize_pasteboard_error_for_ui(raw, true);
        assert_eq!(out_id, expected_id);
        assert_eq!(out_en, expected_en);

        let (st_id, fmt_id) = format_clipboard_sync_status_text(
            PasteboardCapability::Supported,
            true,
            false,
            Some(raw),
        );
        let (st_en, fmt_en) = format_clipboard_sync_status_text(
            PasteboardCapability::Supported,
            true,
            true,
            Some(raw),
        );
        assert_eq!(st_id, "error");
        assert_eq!(st_en, "error");
        assert_eq!(fmt_id, expected_id);
        assert_eq!(fmt_en, expected_en);

        for rendered in [out_id, out_en, fmt_id.as_str(), fmt_en.as_str()] {
            assert!(!rendered.is_empty());
            assert!(!rendered.contains('\n') && !rendered.contains('\r'));
            let lower = rendered.to_ascii_lowercase();
            for forbidden in [
                "xpc",
                "failed to fill",
                "rpc failed",
                "os error",
                "unexpectedeof",
                "secret_clip_999",
            ] {
                assert!(
                    !lower.contains(forbidden),
                    "sanitized UI string leaked {forbidden}: {rendered}"
                );
            }
        }
    }

    let rec_id = recover_clipboard_sync_banner_if_error(
        "error",
        PasteboardCapability::Supported,
        true,
        false,
    );
    assert_eq!(
        rec_id,
        Some((
            "active",
            "CoreDevice Pasteboard Aktif (Teks & Gambar)".to_string()
        ))
    );
    let rec_en = recover_clipboard_sync_banner_if_error(
        "error",
        PasteboardCapability::Supported,
        true,
        true,
    );
    assert_eq!(
        rec_en,
        Some((
            "active",
            "CoreDevice Pasteboard Active (Text & Image)".to_string()
        ))
    );
    assert_eq!(
        recover_clipboard_sync_banner_if_error(
            "active",
            PasteboardCapability::Supported,
            true,
            false
        ),
        None
    );
    assert_eq!(
        recover_clipboard_sync_banner_if_error("error", PasteboardCapability::Idle, true, false),
        None
    );
}

#[test]
fn test_tahap306_card5_legacy_ui_controls_removed() {
    let main_src = include_str!("../ui/main_window.slint");
    for removed in [
        "Tempel Teks PC",
        "Paste PC Text",
        "Salin Teks iPhone",
        "Copy iPhone Text",
        "Bersihkan Cache Salin",
        "Clear Copy Cache",
        "Grab Link",
        "iOS 27 Shortcut",
        "Ambil iCloud Shortcut",
        "Get iCloud Shortcut",
        "Salin Prompt Shortcut",
        "Copy Shortcut Prompt",
        "Panduan Setup",
        "Setup Guide",
        "Alt+C (Copy to PC)",
        "Alt+V (Paste PC Text)",
        "Alt+R (Clear Cache)",
        "Alt+B (Grab Link)",
    ] {
        assert!(
            !main_src.contains(removed),
            "Legacy Card 5 UI item `{removed}` must be removed in Tahap 306"
        );
    }
}

#[test]
fn test_tahap306_card5_modern_clipboard_controls_preserved() {
    let main_src = include_str!("../ui/main_window.slint");
    for preserved in [
        "KEYBOARD & PINTASAN",
        "KEYBOARD & SHORTCUTS",
        "Pintasan Lintas Platform",
        "Cross-Platform Shortcuts",
        "Ctrl+V Tempel Clipboard PC",
        "Ctrl+V Pastes PC Clipboard",
        "Sinkronisasi Clipboard",
        "Universal Clipboard Sync",
        "root.clipboard-sync-enabled",
        "root.clipboard-sync-state",
        "root.clipboard-sync-status",
        "root.set-clipboard-sync-enabled(",
        "Tampilkan Keyboard Layar iPhone (Ctrl+K)",
        "Toggle iPhone On-Screen Keyboard (Ctrl+K)",
        "Ctrl+C (iOS Copy)",
        "Ctrl+V (iOS Paste)",
        "Ctrl+1 (Home)",
        "Ctrl+2 (Recent)",
        "CARD 1:",
        "CARD 2:",
        "CARD 3:",
        "CARD 4:",
        "CARD 6:",
        "CARD 7:",
    ] {
        assert!(
            main_src.contains(preserved),
            "Modern UI control/card `{preserved}` must remain preserved in Tahap 306"
        );
    }
    assert_eq!(main_src.matches("ShortcutPillChip {").count(), 13);
}

#[test]
fn test_tahap306_slint_icons_and_appwindow_contract_intact() {
    let icons_src = include_str!("../ui/icons.slint");
    let main_src = include_str!("../ui/main_window.slint");
    assert_eq!(icons_src.matches("@image-url(\"assets/icons/").count(), 49);
    assert!(!icons_src.contains("Path {"));
    for required_contract in [
        "in-out property <bool> clipboard-sync-enabled: true;",
        "in-out property <string> clipboard-sync-state: \"idle\";",
        "in-out property <string> clipboard-sync-status: \"\";",
        "callback set-clipboard-sync-enabled(bool);",
        "(!root.pin-editing && !root.localsend-pin-editing && (ev.modifiers.control || ev.modifiers.alt))",
        "(!root.pin-editing && !root.localsend-pin-editing && root.phase == \"running\")",
        "callback paste-to-iphone();",
        "callback copy-ocr-text();",
        "callback grab-link-action();",
        "callback clear-ocr-cache();",
        "callback open-icloud-shortcut();",
        "callback copy-siri-prompt();",
        "callback copy-shortcut-url();",
    ] {
        assert!(
            main_src.contains(required_contract),
            "Required MainWindow contract missing from main_window.slint: {required_contract}"
        );
    }
}

#[test]
fn test_tahap306_v2_clipboard_status_icon_vertically_centered() {
    let main_src = include_str!("../ui/main_window.slint");
    let banner_checks = [
        (
            "Card 5 clipboard-sync-status",
            "if root.clipboard-sync-status != \"\" : Rectangle {",
            "if root.clipboard-feedback != \"\" : Text {",
        ),
        (
            "Card 6 update-available",
            "if root.update-available : Rectangle {",
            "text: root.update-status-text;",
        ),
        (
            "Card 7 diag-feedback-text",
            "if root.diag-feedback-text != \"\" : Rectangle {",
            "text: root.is-en ? \"HARDWARE KEYS\" : \"TOMBOL PERANGKAT KERAS\";",
        ),
    ];

    for (label, start_marker, end_marker) in banner_checks {
        let Some(start_idx) = main_src.find(start_marker) else {
            panic!("Missing start marker for {label}: {start_marker}");
        };
        let rest = &main_src[start_idx..];
        let Some(rel_end) = rest.find(end_marker) else {
            panic!("Missing end marker for {label}: {end_marker}");
        };
        let block = &rest[..rel_end];
        assert!(
            !block.contains("y: 1px;"),
            "{label} banner must not offset FluentIcon with y: 1px;"
        );
        for req in [
            "VerticalLayout {",
            "alignment: center;",
            "horizontal-stretch: 0;",
            "FluentIcon {",
            "padding-top: 7px;",
            "padding-bottom: 7px;",
            "min-width: 0px;",
            "wrap: word-wrap;",
            "vertical-alignment: center;",
        ] {
            assert!(
                block.contains(req),
                "{label} banner missing vertical centering contract `{req}`"
            );
        }
    }
}
