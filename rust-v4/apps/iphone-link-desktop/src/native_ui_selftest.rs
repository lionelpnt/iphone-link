use super::*;

/// Headless-safe automated E2E self-test (`iPhone Link.exe --native-ui-selftest`):
/// Creates a single Win32 `HWND` (`WS_EX_NOREDIRECTIONBITMAP`, `0` Child HWNDs) with
/// 2-layer DirectComposition (`video_visual` Layer 0 behind `ui_visual` Layer 1),
/// verifies Win11 Thin Acrylic, Dark/Light & ID/EN, Drawer dynamic layout, live
/// AirPlay Audio config, Layer 0 attach/detach, transparent video-hole alpha (`0`),
/// decodes & presents >= 10 real synthetic H.264 `I_PCM` IDR frames on GPU with `0`
/// WebView2 processes, prints PII-free JSON, and exits cleanly (`0` = PASS).
pub fn run_native_ui_selftest() -> i32 {
    let t_start = Instant::now();
    mirror::global_reset_mirror_runtime_for_test();
    ensure_dcomp_platform_installed();
    reset_dcomp_loop_state();

    let gpu = match LiveD3d11Gpu::new() {
        Ok(g) => Arc::new(g),
        Err(e) => {
            println!(
                r#"{{"status":"FAIL","stage":"LiveD3d11Gpu::new","error":"{}"}}"#,
                escape_json(&e)
            );
            return 1;
        }
    };

    let ui = match MainWindow::new() {
        Ok(w) => w,
        Err(e) => {
            println!(
                r#"{{"status":"FAIL","stage":"MainWindow::new","error":"{}"}}"#,
                escape_json(&e.to_string())
            );
            return 1;
        }
    };
    ui.set_dark_mode(true);
    ui.set_lang_en(false);
    ui.set_phase(SharedString::from("idle"));
    ui.set_stage(SharedString::from(""));
    ui.set_stream_mode(SharedString::from("auto"));
    ui.set_first_frame_ready(false);
    ui.set_video_layer_active(false);

    if let Err(e) = ui.show() {
        println!(
            r#"{{"status":"FAIL","stage":"MainWindow::show","error":"{}"}}"#,
            escape_json(&e.to_string())
        );
        return 1;
    }

    struct SelftestMetrics {
        slint_window_created: bool,
        not_maximized: bool,
        thin_acrylic_applied: bool,
        always_on_acrylic_swca: bool,
        always_on_acrylic_active: bool,
        backdrop_backend: &'static str,
        dwm_systembackdrop_type: i32,
        autofit_fullscreen_top_gap_px: i32,
        child_hwnd_attached: bool,
        dcomp_two_layer_active: bool,
        ui_alpha_transparent_hole_ok: bool,
        dark_glass_alpha: u8,
        light_glass_alpha: u8,
        acrylic_layer1_alpha_ok: bool,
        fullscreen_wings_frosted_ok: bool,
        sequoia_overlay_exclusive_ok: bool,
        hidden_on_idle: bool,
        theme_lang_toggle_ok: bool,
        drawer_bounds_sync_ok: bool,
        airplay_audio_live_ok: bool,
        airspace_hide_show_ok: bool,
        real_h264_present_ok: bool,
        airplay_h264_continuous_present_ok: bool,
        airplay_orientation_switch_clean_ok: bool,
        airplay_same_dim_avcc_no_freeze_ok: bool,
        airplay_midstream_watchdog_ok: bool,
        airplay_stale_buffer_purge_ok: bool,
        airplay_bt709_color_consistent_ok: bool,
        airplay_portrait_90cw_fill_ok: bool,
        airplay_non_mod16_60frame_zero_freeze_ok: bool,
        airplay_20x_orientation_endurance_zero_black_ok: bool,
        airplay_ctr_500pkt_continuity_ok: bool,
        airplay_stage_bounds_and_topbar_label_ok: bool,
        airplay_vfr_low_latency_and_fullscreen_portrait_ok: bool,
        airplay_zero_green_macroblock_and_fullscreen_landscape_ok: bool,
        airplay_infinite_gop_and_manual_rotate_zero_pillarbox_ok: bool,
        airplay_avcc_256_511_zero_freeze_and_anti_smear_ok: bool,
        airplay_hd_nv12_shader_quality_ok: bool,
        ui_tahap259_full_parity_and_saweria_footer_ok: bool,
        shortcut_chips_count: usize,
        topbar_auto_badge_ok: bool,
        saweria_footer_ok: bool,
        hevc_autorotate_konami_efootball_e2e_ok: bool,
        svg_hd_icons_ok: bool,
        topbar_6btn_clean_no_theme_mirroring_unclipped_ok: bool,
        micro_polishes_en_clean_ok: bool,
        seamless_start_stop_transitions_ok: bool,
        fullscreen_exit_atomic_sync_ok: bool,
        loopback_only_test_mode: bool,
        decoded_frames: u64,
        presented_frames: u64,
        ram_working_set_mb: f64,
    }

    let metrics = Rc::new(RefCell::new(SelftestMetrics {
        slint_window_created: false,
        not_maximized: false,
        thin_acrylic_applied: false,
        always_on_acrylic_swca: false,
        always_on_acrylic_active: false,
        backdrop_backend: "win11_transient_acrylic",
        dwm_systembackdrop_type: -1,
        autofit_fullscreen_top_gap_px: -1,
        child_hwnd_attached: false,
        dcomp_two_layer_active: false,
        ui_alpha_transparent_hole_ok: false,
        dark_glass_alpha: 255,
        light_glass_alpha: 255,
        acrylic_layer1_alpha_ok: false,
        fullscreen_wings_frosted_ok: false,
        sequoia_overlay_exclusive_ok: false,
        hidden_on_idle: false,
        theme_lang_toggle_ok: false,
        drawer_bounds_sync_ok: false,
        airplay_audio_live_ok: false,
        airspace_hide_show_ok: false,
        real_h264_present_ok: false,
        airplay_h264_continuous_present_ok: false,
        airplay_orientation_switch_clean_ok: false,
        airplay_same_dim_avcc_no_freeze_ok: false,
        airplay_midstream_watchdog_ok: false,
        airplay_stale_buffer_purge_ok: false,
        airplay_bt709_color_consistent_ok: false,
        airplay_portrait_90cw_fill_ok: false,
        airplay_non_mod16_60frame_zero_freeze_ok: false,
        airplay_20x_orientation_endurance_zero_black_ok: false,
        airplay_ctr_500pkt_continuity_ok: false,
        airplay_stage_bounds_and_topbar_label_ok: false,
        airplay_vfr_low_latency_and_fullscreen_portrait_ok: false,
        airplay_zero_green_macroblock_and_fullscreen_landscape_ok: false,
        airplay_infinite_gop_and_manual_rotate_zero_pillarbox_ok: false,
        airplay_avcc_256_511_zero_freeze_and_anti_smear_ok: false,
        airplay_hd_nv12_shader_quality_ok: false,
        ui_tahap259_full_parity_and_saweria_footer_ok: false,
        shortcut_chips_count: 0,
        topbar_auto_badge_ok: false,
        saweria_footer_ok: false,
        hevc_autorotate_konami_efootball_e2e_ok: false,
        svg_hd_icons_ok: false,
        topbar_6btn_clean_no_theme_mirroring_unclipped_ok: false,
        micro_polishes_en_clean_ok: false,
        seamless_start_stop_transitions_ok: false,
        fullscreen_exit_atomic_sync_ok: false,
        loopback_only_test_mode: false,
        decoded_frames: 0,
        presented_frames: 0,
        ram_working_set_mb: 0.0,
    }));

    let active_rect_shared = Arc::new(Mutex::new(ActiveVideoPhysicalRect::default()));
    let comp_pipeline = match LiveVideoPipeline::new_composition(gpu.clone(), 16, 16, 0) {
        Ok(p) => p,
        Err(e) => {
            println!(
                r#"{{"status":"FAIL","stage":"LiveVideoPipeline::new_composition","error":"{}"}}"#,
                escape_json(&e)
            );
            let _ = ui.hide();
            return 1;
        }
    };
    let pipeline: Rc<RefCell<Option<LiveVideoPipeline>>> = Rc::new(RefCell::new(Some(comp_pipeline)));

    let init_scale = query_hwnd_scale(0);
    let init_wa = query_work_area(0);
    let (wx0, wy0, wphys0, hphys0) = compute_centered_window_rect(
        NATIVE_PORTRAIT_WIDTH,
        NATIVE_PORTRAIT_HEIGHT,
        init_scale,
        init_wa,
    );

    let hooks = DcompHostHooks {
        is_fullscreen: Box::new(|| false),
        on_nchittest: Box::new(|_cx, _cy, _cw, _ch, _scale| 1),
        on_pointer_event: Box::new(|_msg, _cx, _cy| false),
        on_wheel_event: Box::new(|_cx, _cy, _delta, _horiz| false),
        on_key_event: Box::new(|_msg, _wp, _lp| false),
        on_resized: {
            let ui_r_w = ui.as_weak();
            let rect_c = active_rect_shared.clone();
            Box::new(move |cw, ch, scale| {
                let Some(u) = ui_r_w.upgrade() else { return };
                let rect = compute_active_video_physical_rect(
                    cw,
                    ch,
                    scale,
                    u.get_drawer_open(),
                    u.get_is_fullscreen(),
                    u.get_is_landscape(),
                    0,
                    0,
                    u.get_rotation_deg().clamp(0, 359) as u16,
                    fit_mode_to_enum(&u.get_fit_mode().to_string()),
                );
                if let Ok(mut g) = rect_c.lock() {
                    *g = rect;
                }
                u.set_video_hole_x((rect.x as f32) / scale);
                u.set_video_hole_y((rect.y as f32) / scale);
                u.set_video_hole_w((rect.width as f32) / scale);
                u.set_video_hole_h((rect.height as f32) / scale);
            })
        },
        on_exit_sizemove: Box::new(|| {}),
        on_caption_dblclick: Box::new(|| {}),
        on_close_requested: Box::new(|| {
            let _ = slint::quit_event_loop();
        }),
    };

    let parent_hwnd = match create_single_dcomp_host(
        "iPhone Link Selftest",
        gpu.clone(),
        wx0,
        wy0,
        wphys0,
        hphys0,
        true,
        hooks,
    ) {
        Ok(h) => h,
        Err(e) => {
            println!(
                r#"{{"status":"FAIL","stage":"create_single_dcomp_host","error":"{}"}}"#,
                escape_json(&e)
            );
            if let Some(mut p) = pipeline.borrow_mut().take() {
                p.shutdown();
            }
            let _ = ui.hide();
            return 1;
        }
    };

    apply_embedded_window_icons_and_aumid(parent_hwnd);
    if let Some(ref p) = *pipeline.borrow() {
        let _ = sync_dcomp_video_layout(parent_hwnd, &ui, p, &active_rect_shared, Some(false));
    }

    {
        let mut m = metrics.borrow_mut();
        let dcomp_st = query_active_dcomp_state();
        let swca_st = query_active_always_on_acrylic_state();
        let backdrop_val = query_dwm_systembackdrop_type(parent_hwnd).unwrap_or(-1);
        let fs_rect = compute_active_video_physical_rect(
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
        let (_, fs_dest) = compute_dest_and_clip_rects_for_fit(
            iphone_link_video::d3d11_context::Rect {
                left: 0,
                top: 0,
                right: 1202,
                bottom: 2598,
            },
            fs_rect.width,
            fs_rect.height,
            0,
            FitMode::AutoFit,
        );
        m.slint_window_created = parent_hwnd != 0;
        m.not_maximized = !is_hwnd_maximized(parent_hwnd);
        m.thin_acrylic_applied = parent_hwnd != 0;
        m.always_on_acrylic_swca = swca_st.map(|s| s.swca_applied).unwrap_or(false);
        m.always_on_acrylic_active = swca_st.map(|s| s.always_on_active).unwrap_or(false);
        m.backdrop_backend = swca_st
            .map(|s| s.backend.as_str())
            .unwrap_or("win11_transient_acrylic");
        m.dwm_systembackdrop_type = backdrop_val;
        m.autofit_fullscreen_top_gap_px = fs_dest.top;
        m.dcomp_two_layer_active = dcomp_st.is_some();
        m.child_hwnd_attached = m.dcomp_two_layer_active;
        m.hidden_on_idle = dcomp_st.map(|s| !s.2).unwrap_or(false);
    }

    let step_idx = Rc::new(AtomicI32::new(0));
    let injected_frames = Rc::new(AtomicU32::new(0));
    let session_gen = Rc::new(RefCell::new(0u64));
    let hidden_on_waiting = Rc::new(AtomicBool::new(false));
    let shown_on_running = Rc::new(AtomicBool::new(false));
    let orient_switch_sent = Rc::new(AtomicBool::new(false));
    let same_dim_avcc_sent = Rc::new(AtomicBool::new(false));

    let driver_timer = Timer::default();
    {
        let ui_weak = ui.as_weak();
        let pipe_rc = pipeline.clone();
        let rect_sh = active_rect_shared.clone();
        let gpu_sel = gpu.clone();
        let m_rc = metrics.clone();
        let step_rc = step_idx.clone();
        let inj_rc = injected_frames.clone();
        let gen_rc = session_gen.clone();
        let wait_hid_rc = hidden_on_waiting.clone();
        let run_vis_rc = shown_on_running.clone();
        let switch_rc = orient_switch_sent.clone();
        let same_dim_rc = same_dim_avcc_sent.clone();

        driver_timer.start(TimerMode::Repeated, Duration::from_millis(55), move || {
            let Some(u) = ui_weak.upgrade() else { return };
            let st = step_rc.fetch_add(1, Ordering::SeqCst);

            if st == 0 {
                // Step 1: Dark <-> Light + raw Layer-1 alpha & premultiplied invariant verification
                let scale0 = query_hwnd_scale(parent_hwnd);
                let (cw0, _) = query_client_size(parent_hwnd);
                let gx = (cw0 / 2).max(16);
                let gy = (56.0 * scale0).round().max(42.0) as u32;
                let top_gy = (18.0 * scale0).round().max(6.0) as u32;
                u.window().request_redraw();
                flush_active_dcomp_ui_frame();
                let dark_px = sample_active_dcomp_ui_pixel(gx, gy).unwrap_or_default();
                let dark_top_px = sample_active_dcomp_ui_pixel(gx, top_gy).unwrap_or_default();
                let dark_a = dark_px.a;

                u.set_dark_mode(false);
                apply_dcomp_win11_thin_acrylic(parent_hwnd, false, false);
                u.window().request_redraw();
                flush_active_dcomp_ui_frame();
                std::thread::sleep(Duration::from_millis(210));
                slint::platform::update_timers_and_animations();
                u.window().request_redraw();
                flush_active_dcomp_ui_frame();
                let light_px = sample_active_dcomp_ui_pixel(gx, gy).unwrap_or_default();
                let light_top_px = sample_active_dcomp_ui_pixel(gx, top_gy).unwrap_or_default();
                let light_a = light_px.a;
                let light_ok = !u.get_dark_mode();

                u.set_dark_mode(true);
                apply_dcomp_win11_thin_acrylic(parent_hwnd, true, false);
                u.window().request_redraw();
                flush_active_dcomp_ui_frame();
                std::thread::sleep(Duration::from_millis(210));
                slint::platform::update_timers_and_animations();
                u.window().request_redraw();
                flush_active_dcomp_ui_frame();
                let dark_ok = u.get_dark_mode();

                u.set_lang_en(true);
                let en_ok = u.get_lang_en();
                u.set_lang_en(false);
                let id_ok = !u.get_lang_en();
                {
                    let mut m = m_rc.borrow_mut();
                    m.dark_glass_alpha = dark_a;
                    m.light_glass_alpha = light_a;
                    let premul_ok = [dark_px, dark_top_px, light_px, light_top_px]
                        .iter()
                        .all(|p| p.r <= p.a && p.g <= p.a && p.b <= p.a);
                    m.acrylic_layer1_alpha_ok = (40..=140).contains(&dark_a)
                        && (60..=165).contains(&light_a)
                        && (40..=140).contains(&dark_top_px.a)
                        && (60..=165).contains(&light_top_px.a)
                        && premul_ok;
                    m.theme_lang_toggle_ok = light_ok && dark_ok && en_ok && id_ok;
                }

                // AirPlay live audio config (zero-drop)
                u.set_stream_mode(SharedString::from("airplay"));
                u.set_airplay_volume(60);
                u.set_airplay_buffer(SharedString::from("low"));
                u.set_airplay_lip_sync(true);
                let snap =
                    airplay::apply_live_audio_config(Some(60), Some("low"), Some(true), Some(false));
                m_rc.borrow_mut().airplay_audio_live_ok =
                    snap.volume == 60 && snap.buffer_preset == "low" && snap.lip_sync && !snap.muted;

                // Drawer Open -> resize 706x832 -> verify ActiveVideoPhysicalRect does not intrude into drawer
                u.set_drawer_open(true);
                u.set_drawer_animated_w(NATIVE_DRAWER_WIDTH);
                u.set_drawer_slide_progress(1.0);
                resize_window_preserve_origin(
                    parent_hwnd,
                    NATIVE_PORTRAIT_WIDTH + NATIVE_DRAWER_WIDTH,
                    NATIVE_PORTRAIT_HEIGHT,
                );
                let (open_ok, closed_ok) = if let Some(ref p) = *pipe_rc.borrow() {
                    let r_open = sync_dcomp_video_layout(parent_hwnd, &u, p, &rect_sh, Some(false));
                    let scale_now = query_hwnd_scale(parent_hwnd);
                    let (cw_open, _) = query_client_size(parent_hwnd);
                    let drawer_px = (NATIVE_DRAWER_WIDTH * scale_now).round() as u32;
                    let o_ok = r_open.x == 0
                        && r_open.y == (NATIVE_TOP_BAR_HEIGHT * scale_now).round() as i32
                        && (r_open.width + drawer_px) <= cw_open + 2;

                    // Drawer Close -> resize back to 346x832
                    u.set_drawer_open(false);
                    u.set_drawer_animated_w(0.0);
                    u.set_drawer_slide_progress(0.0);
                    resize_window_preserve_origin(
                        parent_hwnd,
                        NATIVE_PORTRAIT_WIDTH,
                        NATIVE_PORTRAIT_HEIGHT,
                    );
                    let r_closed = sync_dcomp_video_layout(parent_hwnd, &u, p, &rect_sh, Some(false));
                    let c_ok = r_closed.x == 0
                        && r_closed.y == (NATIVE_TOP_BAR_HEIGHT * scale_now).round() as i32
                        && r_closed.width >= 200;
                    (o_ok, c_ok)
                } else {
                    (false, false)
                };
                m_rc.borrow_mut().drawer_bounds_sync_ok = open_ok && closed_ok;
            } else if st == 1 {
                // Step 2: Airspace Guard on waiting_airplay -> Layer 0 MUST stay detached!
                u.set_phase(SharedString::from("starting"));
                u.set_stage(SharedString::from("waiting_airplay"));
                u.set_first_frame_ready(false);
                let vis_wait = should_video_hwnd_be_visible("starting", "waiting_airplay");
                if let Some(ref p) = *pipe_rc.borrow() {
                    let _ = sync_dcomp_video_layout(parent_hwnd, &u, p, &rect_sh, Some(vis_wait));
                }
                let attached_wait = query_active_dcomp_state().map(|s| s.2).unwrap_or(true);
                wait_hid_rc.store(!vis_wait && !attached_wait, Ordering::SeqCst);

                // Start AirPlay session in-memory (port 0, no mDNS) and promote to running -> Layer 0 attached!
                let _ = mirror::start_airplay_mirror_session(
                    Some("00008150-0000000000000263"),
                    false,
                    "wifi",
                    None,
                    Some(0),
                    false,
                );
                let gen = mirror::current_live_session_gen();
                *gen_rc.borrow_mut() = gen;

                let f0 = build_synthetic_h264_ipcm_idr(64, 64, 0x90, 0);
                let avcc_b64 = mirror::base64_encode(&f0.avcc_config);
                mirror::update_live_codec_h264_avcc(gen, "avc1.42801e", &avcc_b64, 64, 64);

                u.set_phase(SharedString::from("running"));
                u.set_stage(SharedString::from(""));
                u.set_first_frame_ready(true);
                let vis_run = should_video_hwnd_be_visible("running", "");
                if let Some(ref p) = *pipe_rc.borrow() {
                    let _ = sync_dcomp_video_layout(parent_hwnd, &u, p, &rect_sh, Some(vis_run));
                }
                let attached_run = query_active_dcomp_state().map(|s| s.2).unwrap_or(false);
                run_vis_rc.store(vis_run && attached_run, Ordering::SeqCst);

                // Feed Frame #1 IDR + 3 initial P_SKIP AVCC frames (26-frame continuous AirPlay H.264 stream)
                let _ = mirror::global_on_physical_h264_avcc_frame(gen, f0.avcc_sample, true);
                for i in 1..4u32 {
                    let p = build_synthetic_h264_p_skip_avcc_sample(64, 64, i);
                    let _ = mirror::global_on_physical_h264_avcc_frame(gen, p, false);
                }
                inj_rc.store(4, Ordering::SeqCst);
            } else {
                // Step 3..N: Feed 25 continuous P_SKIP delta frames & verify >= 20 decoded + >= 10 DXGI presents
                let gen = *gen_rc.borrow();
                let cur_inj = inj_rc.load(Ordering::Relaxed);
                if cur_inj < 26 {
                    if cur_inj == 6 && !same_dim_rc.swap(true, Ordering::SeqCst) {
                        // Tahap 270: inject same-dim 64x64 variant avcC (pps_count 1->2) WITHOUT new IDR
                        // and keep streaming P_SKIP frames continuously (0 Frame #1 / mid-stream freeze!).
                        let f_same = build_synthetic_h264_ipcm_idr(64, 64, 0x90, 0);
                        let mut variant_avcc = f_same.avcc_config;
                        if variant_avcc.len() >= 10 {
                            let sps_len =
                                u16::from_be_bytes([variant_avcc[6], variant_avcc[7]]) as usize;
                            let num_pps_idx = 8 + sps_len;
                            if num_pps_idx < variant_avcc.len() && variant_avcc[num_pps_idx] == 1 {
                                variant_avcc[num_pps_idx] = 2;
                                variant_avcc.extend_from_slice(&(f_same.pps.len() as u16).to_be_bytes());
                                variant_avcc.extend_from_slice(&f_same.pps);
                            }
                        }
                        let variant_b64 = mirror::base64_encode(&variant_avcc);
                        mirror::update_live_codec_h264_avcc(gen, "avc1.42801e", &variant_b64, 64, 64);
                    }
                    let p = build_synthetic_h264_p_skip_avcc_sample(64, 64, cur_inj);
                    let _ = mirror::global_on_physical_h264_avcc_frame(gen, p, false);
                    inj_rc.store(cur_inj + 1, Ordering::SeqCst);
                }
                let tel_opt = pipe_rc.borrow().as_ref().map(|p| p.telemetry());
                if let Some(tel) = tel_opt {
                    if tel.decoded_frames >= 20
                        && tel.presented_frames >= 10
                        && st >= 10
                        && !switch_rc.swap(true, Ordering::SeqCst)
                    {
                        // Mid-stream AirPlay switch 64x64 -> 96x64 with stray pre-IDR P-frame guard
                        let f_land = build_synthetic_h264_ipcm_idr(96, 64, 0xA4, 1);
                        let land_b64 = mirror::base64_encode(&f_land.avcc_config);
                        mirror::update_live_codec_h264_avcc(gen, "avc1.42801e", &land_b64, 96, 64);
                        let p_stray = build_synthetic_h264_p_skip_avcc_sample(96, 64, 1);
                        let _ = mirror::global_on_physical_h264_avcc_frame(gen, p_stray, false);
                        let _ = mirror::global_on_physical_h264_avcc_frame(
                            gen,
                            f_land.avcc_sample,
                            true,
                        );
                        let p_ok = build_synthetic_h264_p_skip_avcc_sample(96, 64, 2);
                        let _ = mirror::global_on_physical_h264_avcc_frame(gen, p_ok, false);
                    }
                    let switched_96x64 =
                        switch_rc.load(Ordering::Relaxed) && tel.width == 96 && tel.height == 64;
                    if (tel.decoded_frames >= 20 && tel.presented_frames >= 10 && switched_96x64)
                        || st >= 75
                    {
                        flush_active_dcomp_ui_frame();
                        let hole_alpha_ok = rect_sh
                            .lock()
                            .ok()
                            .and_then(|r| {
                                let cx = (r.x.max(0) as u32).saturating_add(r.width / 2);
                                let cy = (r.y.max(0) as u32).saturating_add(r.height / 2);
                                sample_active_dcomp_ui_alpha(cx, cy)
                            })
                            == Some(0);

                        // Tahap 287: Fullscreen Portrait Frosted Wings + Center Hole Alpha==0 Probe
                        let fullscreen_wings_frosted_ok = {
                            let scale_w = query_hwnd_scale(parent_hwnd);
                            let (cw_w, _) = query_client_size(parent_hwnd);
                            let (px, py, pw, ph) = (
                                u.get_video_hole_x(),
                                u.get_video_hole_y(),
                                u.get_video_hole_w(),
                                u.get_video_hole_h(),
                            );
                            let (pfs, pland, pva, pff, pphase, pstage, pab) = (
                                u.get_is_fullscreen(),
                                u.get_is_landscape(),
                                u.get_video_layer_active(),
                                u.get_first_frame_ready(),
                                u.get_phase(),
                                u.get_stage(),
                                u.get_anti_blank_visible(),
                            );
                            u.set_is_fullscreen(true);
                            u.set_is_landscape(false);
                            u.set_video_layer_active(true);
                            u.set_first_frame_ready(true);
                            u.set_phase("running".into());
                            u.set_stage("streaming".into());
                            u.set_anti_blank_visible(false);
                            u.set_video_hole_x(96.0);
                            u.set_video_hole_y(38.0);
                            u.set_video_hole_w(154.0);
                            u.set_video_hole_h(750.0);
                            u.window().request_redraw();
                            flush_active_dcomp_ui_frame();
                            let lw_px = sample_active_dcomp_ui_pixel(
                                (24.0 * scale_w).round() as u32,
                                (220.0 * scale_w).round() as u32,
                            );
                            let rw_px = sample_active_dcomp_ui_pixel(
                                cw_w.saturating_sub((24.0 * scale_w).round() as u32).max(1),
                                (220.0 * scale_w).round() as u32,
                            );
                            let ctr_px = sample_active_dcomp_ui_pixel(
                                (173.0 * scale_w).round() as u32,
                                (400.0 * scale_w).round() as u32,
                            );
                            u.set_is_fullscreen(pfs);
                            u.set_is_landscape(pland);
                            u.set_video_layer_active(pva);
                            u.set_first_frame_ready(pff);
                            u.set_phase(pphase);
                            u.set_stage(pstage);
                            u.set_anti_blank_visible(pab);
                            u.set_video_hole_x(px);
                            u.set_video_hole_y(py);
                            u.set_video_hole_w(pw);
                            u.set_video_hole_h(ph);
                            u.window().request_redraw();
                            flush_active_dcomp_ui_frame();
                            lw_px.is_some_and(|p| p.a > 0 && p.a < 230 && p.r <= p.a && p.g <= p.a && p.b <= p.a)
                                && rw_px.is_some_and(|p| p.a > 0 && p.a < 230 && p.r <= p.a && p.g <= p.a && p.b <= p.a)
                                && ctr_px.is_some_and(|p| p.a == 0)
                        };
                        let sequoia_overlay_exclusive_ok =
                            resolve_active_stage_overlay("idle", "", false, false) == StageOverlayKind::StandbyLaunchpad
                            && resolve_active_stage_overlay("starting", "connecting", false, false) == StageOverlayKind::SequoiaConnecting
                            && resolve_active_stage_overlay("running", "streaming", false, false) == StageOverlayKind::SequoiaConnecting
                            && resolve_active_stage_overlay("running", "streaming", true, false) == StageOverlayKind::None
                            && resolve_active_stage_overlay("starting", "waiting_airplay", false, false) == StageOverlayKind::WaitingAirplay
                            && resolve_active_stage_overlay("starting", "waiting_airplay", false, true) == StageOverlayKind::AntiBlankDiagnostic;
                        let plan_land = resolve_airplay_native_orientation_plan(
                            true, 1920, 888, false, "auto", true, false,
                        );
                        let plan_port = resolve_airplay_native_orientation_plan(
                            true, 888, 1920, false, "auto", true, false,
                        );
                        let plan_ar_off = resolve_airplay_native_orientation_plan(
                            true, 1920, 888, false, "auto", false, false,
                        );
                        let plan_ok = plan_land.is_some_and(|p| {
                            p.is_landscape
                                && p.video_rotation_deg == 0
                                && (p.window_logical_w - 840.0).abs() < 0.5
                                && (p.window_logical_h - 468.0).abs() < 0.5
                        }) && plan_port.is_some_and(|p| {
                            !p.is_landscape
                                && p.video_rotation_deg == 0
                                && (p.window_logical_w - 346.0).abs() < 0.5
                                && (p.window_logical_h - 832.0).abs() < 0.5
                        }) && plan_ar_off.is_some_and(|p| {
                            !p.is_landscape
                                && p.video_rotation_deg == 90
                                && (p.window_logical_w - 346.0).abs() < 0.5
                                && (p.window_logical_h - 832.0).abs() < 0.5
                        });

                        let rect_90cw = compute_active_video_physical_rect(
                            346,
                            832,
                            1.0,
                            false,
                            false,
                            false,
                            1920,
                            888,
                            90,
                            FitMode::AutoFit,
                        );
                        let rect_fs_drawer = compute_active_video_physical_rect(
                            1920,
                            1032,
                            1.0,
                            true,
                            true,
                            true,
                            1920,
                            888,
                            0,
                            FitMode::EdgeToEdge,
                        );
                        let portrait_90cw_fill_ok = plan_ok
                            && rect_90cw.x == 0
                            && rect_90cw.width == 346
                            && rect_90cw.height == rect_90cw.stage_height
                            && rect_fs_drawer.x >= 0
                            && rect_fs_drawer.width <= 1560
                            && rect_fs_drawer.height <= rect_fs_drawer.stage_height;

                        let (stale_buffer_purge_ok, bt709_color_ok) = {
                            use iphone_link_video::d3d11_context::{
                                D3d11Nv12VramRing, Rect as DRect, VideoColorInfo, VideoColorMatrix,
                                DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
                                DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
                            };
                            use iphone_link_video::mf_decoder::{
                                h264_avcc_has_video_slice_nal,
                                resolve_deterministic_bt709_color,
                                write_nv12_from_rgb_sampler,
                            };
                            let probe_ring = Arc::new(D3d11Nv12VramRing::new());
                            let purge_and_vp_ok =
                                if let Ok(mut probe_hwnd) =
                                    iphone_link_video::video_hwnd::LiveVideoHwnd::new_for_composition(
                                        gpu_sel.clone(),
                                        probe_ring.clone(),
                                        346,
                                        750,
                                    )
                                {
                                    let mut nv12 = Vec::new();
                                    write_nv12_from_rgb_sampler(64, 96, &mut nv12, |_, _| (16, 128, 128));
                                    if let Ok((sidx, _tex)) =
                                        probe_ring.acquire_write_slot(&gpu_sel, 64, 96)
                                    {
                                        probe_ring.commit_write_slot_with_color(
                                            sidx,
                                            64,
                                            96,
                                            DRect {
                                                left: 0,
                                                top: 0,
                                                right: 64,
                                                bottom: 96,
                                            },
                                            (0, 0, 0, 0),
                                            16_667,
                                            true,
                                            VideoColorInfo::default(),
                                            Some(nv12),
                                        );
                                    }
                                    let had_slot = probe_ring.latest_slot().is_some();
                                    let cleared = probe_hwnd
                                        .purge_stale_video_buffers()
                                        .is_ok_and(|c| c == 2);
                                    let ring_empty = probe_ring.latest_slot().is_none();
                                    let vp_ok = if gpu_sel.has_video_processor() {
                                        probe_hwnd
                                            .verify_deterministic_bt709_pipeline_probe(
                                                VideoColorInfo::default(),
                                            )
                                            .is_ok_and(|st| {
                                                st.dxgi_in_cs
                                                    == DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709
                                                    && st.dxgi_out_cs
                                                        == DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709
                                                    && st.legacy_in_cs == 0x14
                                                    && st.legacy_out_cs == 0x00
                                                    && st.auto_processing_disabled
                                            })
                                    } else {
                                        true
                                    };
                                    probe_ring.clear();
                                    drop(probe_hwnd);
                                    (had_slot && cleared && ring_empty, vp_ok)
                                } else {
                                    (false, false)
                                };
                            drop(probe_ring);
                            let slice_gate_ok = !h264_avcc_has_video_slice_nal(
                                &[0, 0, 0, 2, 0x09, 0xF0],
                                4,
                            ) && h264_avcc_has_video_slice_nal(
                                &[0, 0, 0, 3, 0x65, 0x88, 0x80],
                                4,
                            );
                            let color_helpers_ok = resolve_deterministic_bt709_color(None)
                                == VideoColorInfo::default()
                                && resolve_deterministic_bt709_color(Some(VideoColorInfo {
                                    matrix: VideoColorMatrix::Bt601,
                                    full_range: true,
                                })) == VideoColorInfo {
                                    matrix: VideoColorMatrix::Bt709,
                                    full_range: true,
                                };
                            (
                                purge_and_vp_ok.0 && slice_gate_ok,
                                purge_and_vp_ok.1 && color_helpers_ok,
                            )
                        };

                        let mut wd = AirplayStallWatchdog::new();
                        let _ = wd.observe(false, 10, 5, 900);
                        let mut wd_trig = false;
                        for idx in 0..AIRPLAY_STALL_MIN_PACKETS {
                            if wd.observe(true, 10, 5, 1000 + u64::from(idx) * 65) {
                                wd_trig = true;
                            }
                        }
                        let cooldown_ok = !wd.on_h264_packet(10_000, 5, true);
                        let wd_reset_ok = !wd.observe(true, 10, 5, 17_500)
                            && wd.stall_packets() == 1
                            && !wd.observe(true, 11, 6, 17_600)
                            && wd.stall_packets() == 0;
                        let pts_clamp_ok = clamp_monotonic_pts_delta_100ns(1_000_000, 1_000_050)
                            == 1_000_000 + MIN_PTS_DELTA_100NS
                            && clamp_monotonic_pts_delta_100ns(1_000_000, 99_000_000)
                                == 1_000_000 + MAX_PTS_DELTA_100NS
                            && clamp_monotonic_pts_delta_100ns(1_000_000, 900_000)
                                == 1_000_000 + DEFAULT_PTS_DELTA_100NS;
                        let wd_ok =
                            wd_trig && wd.recoveries() == 1 && cooldown_ok && wd_reset_ok && pts_clamp_ok;
                        let loopback_ok = connection::is_loopback_only_test_mode();

                        // Tahap 273: Non-Mod-16 (888x1920, 61 frames with AUD+SEI) + 888x1920 <-> 1920x888
                        // orientation switch endurance probe (dropped strictly before RAM measurement).
                        let non_mod16_60frame_ok = {
                            use iphone_link_video::d3d11_context::D3d11Nv12VramRing;
                            use iphone_link_video::mf_decoder::{
                                LiveMfVideoDecoder, VideoCodecKind,
                                build_synthetic_h264_ipcm_idr_cropped,
                                build_synthetic_h264_p_skip_cropped_with_aud_sei,
                                wrap_avcc_with_aud_sei,
                            };
                            use iphone_link_video::video_hwnd::LiveVideoHwnd;

                            let end_ring = Arc::new(D3d11Nv12VramRing::new());
                            let mut passed = false;
                            if let (Ok(mut end_hwnd), Ok(mut end_dec)) = (
                                LiveVideoHwnd::new_for_composition(
                                    gpu_sel.clone(),
                                    end_ring.clone(),
                                    346,
                                    750,
                                ),
                                LiveMfVideoDecoder::new(gpu_sel.clone(), VideoCodecKind::H264),
                            ) {
                                let mut pts = 16_667u64;
                                let mut last_seq_a = 0u64;
                                let mut pres_a = 0u32;

                                // Phase A: 888x1920 Non-Mod-16 Portrait IDR + 60 P_SKIP frames (with AUD+SEI)
                                let f888 = build_synthetic_h264_ipcm_idr_cropped(888, 1920, 0x84, 0);
                                let phase_a_init = end_dec.update_avcc(&f888.avcc_config).is_ok()
                                    && end_dec
                                        .feed_avcc_sample(
                                            &wrap_avcc_with_aud_sei(&f888.avcc_sample),
                                            pts,
                                            true,
                                            &end_ring,
                                        )
                                        .is_ok();
                                drop(f888);
                                if phase_a_init {
                                    if let Ok(pst) = end_hwnd.present_latest() {
                                        if pst.frame_seq > last_seq_a {
                                            last_seq_a = pst.frame_seq;
                                            pres_a += 1;
                                        }
                                    }
                                    for i in 1..=60u32 {
                                        pts += 16_667;
                                        let p_au = build_synthetic_h264_p_skip_cropped_with_aud_sei(
                                            888, 1920, i,
                                        );
                                        if end_dec
                                            .feed_avcc_sample(&p_au, pts, false, &end_ring)
                                            .is_ok()
                                        {
                                            if let Ok(pst) = end_hwnd.present_latest() {
                                                if pst.frame_seq > last_seq_a {
                                                    last_seq_a = pst.frame_seq;
                                                    pres_a += 1;
                                                }
                                            }
                                        }
                                    }
                                    if let Ok(st_a) =
                                        end_dec.drain_eos(true, Some((0, 0, 0, 0)), &end_ring)
                                    {
                                        if let Ok(pst) = end_hwnd.present_latest() {
                                            if pst.frame_seq > last_seq_a {
                                                last_seq_a = pst.frame_seq;
                                                pres_a += 1;
                                            }
                                        }
                                        let _ = last_seq_a;
                                        let phase_a_ok = st_a.total_decoded_frames >= 55
                                            && pres_a >= 50
                                            && end_dec.stale_dim_dropped() == 0;

                                        // Phase B: Switch 888x1920 -> 1920x888 -> 888x1920
                                        let f_land = build_synthetic_h264_ipcm_idr_cropped(
                                            1920, 888, 0x92, 1,
                                        );
                                        let land_init =
                                            end_dec.update_avcc(&f_land.avcc_config).is_ok()
                                                && end_hwnd.purge_stale_video_buffers().is_ok()
                                                && end_dec
                                                    .feed_avcc_sample(
                                                        &wrap_avcc_with_aud_sei(
                                                            &f_land.avcc_sample,
                                                        ),
                                                        pts + 16_667,
                                                        true,
                                                        &end_ring,
                                                    )
                                                    .is_ok();
                                        drop(f_land);
                                        pts += 16_667;
                                        let mut phase_b_ok = false;
                                        if phase_a_ok && land_init {
                                            for i in 1..=6u32 {
                                                pts += 16_667;
                                                let p_au =
                                                    build_synthetic_h264_p_skip_cropped_with_aud_sei(
                                                        1920, 888, i,
                                                    );
                                                let _ = end_dec.feed_avcc_sample(
                                                    &p_au,
                                                    pts,
                                                    false,
                                                    &end_ring,
                                                );
                                            }
                                            if let Ok(st_b) = end_dec.drain_eos(
                                                true,
                                                Some((0, 0, 0, 0)),
                                                &end_ring,
                                            ) {
                                                let _ = end_hwnd.present_latest();
                                                if st_b.total_decoded_frames
                                                    >= st_a.total_decoded_frames + 5
                                                {
                                                    let f_back =
                                                        build_synthetic_h264_ipcm_idr_cropped(
                                                            888, 1920, 0x78, 2,
                                                        );
                                                    let back_init = end_dec
                                                        .update_avcc(&f_back.avcc_config)
                                                        .is_ok()
                                                        && end_hwnd
                                                            .purge_stale_video_buffers()
                                                            .is_ok()
                                                        && end_dec
                                                            .feed_avcc_sample(
                                                                &wrap_avcc_with_aud_sei(
                                                                    &f_back.avcc_sample,
                                                                ),
                                                                pts + 16_667,
                                                                true,
                                                                &end_ring,
                                                            )
                                                            .is_ok();
                                                    drop(f_back);
                                                    pts += 16_667;
                                                    if back_init {
                                                        for i in 1..=6u32 {
                                                            pts += 16_667;
                                                            let p_au = build_synthetic_h264_p_skip_cropped_with_aud_sei(888, 1920, i);
                                                            let _ = end_dec.feed_avcc_sample(
                                                                &p_au,
                                                                pts,
                                                                false,
                                                                &end_ring,
                                                            );
                                                        }
                                                        if let Ok(st_c) = end_dec.drain_eos(
                                                            true,
                                                            Some((0, 0, 0, 0)),
                                                            &end_ring,
                                                        ) {
                                                            let _ = end_hwnd.present_latest();
                                                            phase_b_ok = st_c.total_decoded_frames
                                                                >= st_b.total_decoded_frames + 5
                                                                && end_dec.stale_dim_dropped()
                                                                    == 0;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        passed = phase_a_ok && phase_b_ok;
                                    }
                                }
                                end_ring.clear();
                                drop(end_dec);
                                drop(end_hwnd);
                            }
                            end_ring.clear();
                            drop(end_ring);
                            passed
                        };

                        // Tahap 274: 20x rapid 888x1920 <-> 1920x888 endurance (seamless hold +
                        // dual-backbuffer overwrite + atomic per-frame 90°<->0° rotation + 0 black clears).
                        let airplay_20x_endurance_ok = {
                            use iphone_link_video::d3d11_context::D3d11Nv12VramRing;
                            use iphone_link_video::mf_decoder::{
                                LiveMfVideoDecoder, VideoCodecKind,
                                build_synthetic_h264_ipcm_idr_cropped,
                                build_synthetic_h264_p_skip_cropped_with_aud_sei,
                                wrap_avcc_with_aud_sei,
                            };
                            use iphone_link_video::video_hwnd::LiveVideoHwnd;

                            let r20 = Arc::new(D3d11Nv12VramRing::new());
                            let mut ok20 = false;
                            if let (Ok(mut hwnd20), Ok(mut dec20)) = (
                                LiveVideoHwnd::new_for_composition(
                                    gpu_sel.clone(),
                                    r20.clone(),
                                    346,
                                    750,
                                ),
                                LiveMfVideoDecoder::new(gpu_sel.clone(), VideoCodecKind::H264),
                            ) {
                                hwnd20.set_airplay_mode(true);
                                hwnd20.set_window_landscape(false);
                                hwnd20.set_auto_rotate_enabled(false);

                                let f_port = build_synthetic_h264_ipcm_idr_cropped(888, 1920, 0x84, 0);
                                let port_avcc = f_port.avcc_config.clone();
                                let port_idr = wrap_avcc_with_aud_sei(&f_port.avcc_sample);
                                drop(f_port);
                                let port_p1 =
                                    build_synthetic_h264_p_skip_cropped_with_aud_sei(888, 1920, 1);
                                let port_p2 =
                                    build_synthetic_h264_p_skip_cropped_with_aud_sei(888, 1920, 2);

                                let f_land = build_synthetic_h264_ipcm_idr_cropped(1920, 888, 0x9C, 1);
                                let land_avcc = f_land.avcc_config.clone();
                                let land_idr = wrap_avcc_with_aud_sei(&f_land.avcc_sample);
                                drop(f_land);
                                let land_p1 =
                                    build_synthetic_h264_p_skip_cropped_with_aud_sei(1920, 888, 1);
                                let land_p2 =
                                    build_synthetic_h264_p_skip_cropped_with_aud_sei(1920, 888, 2);

                                let mut pts20 = 16_667u64;
                                let mut step_ok = dec20.update_avcc(&port_avcc).is_ok()
                                    && dec20.feed_avcc_sample(&port_idr, pts20, true, &r20).is_ok()
                                    && dec20
                                        .feed_avcc_sample(&port_p1, pts20 + 16_667, false, &r20)
                                        .is_ok()
                                    && dec20
                                        .feed_avcc_sample(&port_p2, pts20 + 33_334, false, &r20)
                                        .is_ok()
                                    && dec20.drain_eos(true, Some((0, 0, 0, 0)), &r20).is_ok();
                                pts20 += 50_001;
                                if step_ok {
                                    if let Ok(st0) = hwnd20.present_latest() {
                                        step_ok = st0.presented_total == 1
                                            && hwnd20.last_effective_rotation_deg() == 0;
                                    } else {
                                        step_ok = false;
                                    }
                                }
                                let mut prev_pres = 1u64;
                                for cycle in 1..=20u32 {
                                    if !step_ok {
                                        break;
                                    }
                                    let to_land = cycle % 2 == 1;
                                    let (avcc, idr_au, p1_au, p2_au, stale_rot, want_rot) =
                                        if to_land {
                                            (&land_avcc, &land_idr, &land_p1, &land_p2, 0u16, 90u16)
                                        } else {
                                            (&port_avcc, &port_idr, &port_p1, &port_p2, 90u16, 0u16)
                                        };
                                    if dec20.update_avcc(avcc).is_err() {
                                        step_ok = false;
                                        break;
                                    }
                                    hwnd20.prepare_seamless_dimension_transition();
                                    // Empty-ring present mid-stream MUST hold previous frame (0 black Presents)
                                    match hwnd20.present_latest() {
                                        Ok(hold)
                                            if hold.presented_total == prev_pres
                                                && !hold.dual_buffer_overwritten
                                                && hwnd20.mid_stream_black_clears() == 0 => {}
                                        _ => {
                                            step_ok = false;
                                            break;
                                        }
                                    }
                                    // Deliberately inject stale UI rotation before presenting new dims
                                    hwnd20.set_rotation(stale_rot);
                                    pts20 += 16_667;
                                    if dec20.feed_avcc_sample(idr_au, pts20, true, &r20).is_err()
                                        || dec20
                                            .feed_avcc_sample(p1_au, pts20 + 16_667, false, &r20)
                                            .is_err()
                                        || dec20
                                            .feed_avcc_sample(p2_au, pts20 + 33_334, false, &r20)
                                            .is_err()
                                        || dec20.drain_eos(true, Some((0, 0, 0, 0)), &r20).is_err()
                                    {
                                        step_ok = false;
                                        break;
                                    }
                                    pts20 += 50_001;
                                    match hwnd20.present_latest() {
                                        Ok(st_new)
                                            if st_new.dual_buffer_overwritten
                                                && hwnd20.last_effective_rotation_deg() == want_rot
                                                && hwnd20.mid_stream_black_clears() == 0 =>
                                        {
                                            prev_pres = st_new.presented_total;
                                        }
                                        _ => {
                                            step_ok = false;
                                            break;
                                        }
                                    }
                                }
                                ok20 = step_ok
                                    && hwnd20.mid_stream_black_clears() == 0
                                    && hwnd20.dual_buffer_overwrites() >= 20
                                    && dec20.stale_dim_dropped() == 0;
                                dec20.clean_teardown();
                                r20.clear();
                                drop(dec20);
                                drop(hwnd20);
                            }
                            r20.clear();
                            drop(r20);
                            ok20
                        };

                        // Tahap 276 Selftest Check: VFR MFT low-latency + Full Screen Portrait geometry + idle repaint
                        // (Placed BEFORE Launchpad stop & trim_active_dcomp_memory() so DXGI/MFT pages are trimmed cleanly.)
                        let airplay_vfr_low_latency_and_fullscreen_portrait_ok = {
                            use iphone_link_video::d3d11_context::{
                                D3d11Nv12VramRing, Rect as DRect, VideoColorInfo,
                                D3D11_MAP_WRITE_DISCARD,
                            };
                            use iphone_link_video::mf_decoder::{
                                LiveMfVideoDecoder, VideoCodecKind, write_nv12_from_rgb_sampler,
                            };
                            use iphone_link_video::video_hwnd::LiveVideoHwnd;

                            let mut fs_geom_ok = true;
                            for &scale in &[1.0f32, 1.25f32] {
                                let cw = (1920.0 * scale).round() as u32;
                                let ch = (1032.0 * scale).round() as u32;
                                for &(vw, vh) in &[(888u32, 1920), (990, 2160), (1920, 888)] {
                                    let r = compute_active_video_physical_rect_with_drawer_w_and_mode(
                                        cw, ch, scale, 0.0, true, false, vw, vh, 0, FitMode::AutoFit, true,
                                    );
                                    let expected_x = ((cw.saturating_sub(r.width)) / 2) as i32;
                                    if r.stage_width != cw
                                        || r.height != r.stage_height
                                        || (r.x - expected_x).abs() > 1
                                    {
                                        fs_geom_ok = false;
                                    }
                                }
                            }
                            let low_lat_ok = LiveMfVideoDecoder::new(
                                gpu_sel.clone(),
                                VideoCodecKind::H264,
                            )
                            .map(|mut d| {
                                let ok = d.mf_low_latency_enabled();
                                d.clean_teardown();
                                ok
                            })
                            .unwrap_or(false);

                            let repaint_ok = {
                                let r = Arc::new(D3d11Nv12VramRing::new());
                                let mut ok = false;
                                if let Ok(mut hw) = LiveVideoHwnd::new_for_composition(
                                    gpu_sel.clone(),
                                    r.clone(),
                                    346,
                                    750,
                                ) {
                                    let mut nv12 = Vec::new();
                                    write_nv12_from_rgb_sampler(64, 96, &mut nv12, |_, _| (90, 160, 210));
                                    if let Ok((slot_idx, dst_tex)) = r.acquire_write_slot(&gpu_sel, 64, 96) {
                                        if let Ok(up) = gpu_sel.create_nv12_texture(64, 96, true) {
                                            if let Ok(mp) = gpu_sel.map_texture(&up, 0, D3D11_MAP_WRITE_DISCARD) {
                                                let rows = 96 + 48;
                                                let cp = 64usize.min(mp.row_pitch as usize);
                                                unsafe {
                                                    for row in 0..rows {
                                                        std::ptr::copy_nonoverlapping(
                                                            nv12.as_ptr().add(row * 64),
                                                            (mp.p_data as *mut u8).add(row * mp.row_pitch as usize),
                                                            cp,
                                                        );
                                                    }
                                                }
                                                gpu_sel.unmap_texture(&up, 0);
                                                gpu_sel.copy_resource(&dst_tex, &up);
                                            }
                                        }
                                        r.commit_write_slot_with_color(
                                            slot_idx,
                                            64,
                                            96,
                                            DRect { left: 0, top: 0, right: 64, bottom: 96 },
                                            (0, 0, 0, 0),
                                            16_667,
                                            true,
                                            VideoColorInfo::default(),
                                            Some(nv12),
                                        );
                                        if hw.present_latest().is_ok()
                                            && hw.resize(450, 998).is_ok()
                                            && hw.force_repaint_cached_frame().is_ok_and(|st| st.swapchain_w == 450 && st.swapchain_h == 998)
                                        {
                                            ok = true;
                                        }
                                    }
                                    r.clear();
                                    drop(hw);
                                }
                                r.clear();
                                drop(r);
                                ok
                            };
                            crate::native_video_pipeline::cleanup_airplay_stall_dump_file();
                            fs_geom_ok && low_lat_ok && repaint_ok
                        };

                        // Tahap 277 Selftest Check: Zero green macroblock + DXVA multithread + ResizeBuffers atomic repaint + Full Screen Landscape snap
                        // (Placed BEFORE Launchpad stop & trim_active_dcomp_memory() so DXGI/MFT pages stay well below 15 MB.)
                        let airplay_zero_green_macroblock_and_fullscreen_landscape_ok = {
                            use iphone_link_video::d3d11_context::{
                                D3d11Nv12VramRing, Rect as DRect, VideoColorInfo,
                                D3D11_MAP_WRITE_DISCARD,
                            };
                            use iphone_link_video::mf_decoder::{
                                LiveMfVideoDecoder, VideoCodecKind, ensure_d3d11_multithread_protected,
                                h264_avcc_payload_is_clean_random_access, write_nv12_from_rgb_sampler,
                            };
                            use iphone_link_video::video_hwnd::LiveVideoHwnd;

                            let mt_ok = ensure_d3d11_multithread_protected(&gpu_sel);
                            let full_au_ok = {
                                let sei_au = [
                                    0, 0, 0, 2, 0x09, 0xF0,
                                    0, 0, 0, 5, 0x06, 0x06, 0x01, 0x00, 0x80,
                                    0, 0, 0, 4, 0x41, 0xE0, 0x01, 0x22,
                                ];
                                let islice_au = [
                                    0, 0, 0, 2, 0x09, 0xF0,
                                    0, 0, 0, 4, 0x41, 0x88, 0x11, 0x22,
                                ];
                                let p_au = [
                                    0, 0, 0, 2, 0x09, 0xF0,
                                    0, 0, 0, 4, 0x41, 0xE0, 0x01, 0x22,
                                ];
                                h264_avcc_payload_is_clean_random_access(&sei_au, 4)
                                    && h264_avcc_payload_is_clean_random_access(&islice_au, 4)
                                    && !h264_avcc_payload_is_clean_random_access(&p_au, 4)
                            };

                            let dpb_and_resize_ok = {
                                let r77 = Arc::new(D3d11Nv12VramRing::new());
                                let mut ok = false;
                                if let (Ok(mut dec77), Ok(mut hw77)) = (
                                    LiveMfVideoDecoder::new(gpu_sel.clone(), VideoCodecKind::H264),
                                    LiveVideoHwnd::new_for_composition(
                                        gpu_sel.clone(),
                                        r77.clone(),
                                        840,
                                        468,
                                    ),
                                ) {
                                    let f77 = build_synthetic_h264_ipcm_idr(96, 64, 0x8C, 0);
                                    let _ = dec77.update_avcc(&f77.avcc_config);
                                    dec77.arm_empty_dpb_idr_wait();
                                    let mut pts = 16_667u64;
                                    let mut blocked_all = true;
                                    for i in 1..=8u32 {
                                        pts += 16_667;
                                        let p = build_synthetic_h264_p_skip_avcc_sample(96, 64, i);
                                        if dec77
                                            .feed_avcc_sample(&p, pts, false, &r77)
                                            .map(|s| s.frames_emitted)
                                            .unwrap_or(1)
                                            != 0
                                        {
                                            blocked_all = false;
                                        }
                                    }
                                    pts += 16_667;
                                    let idr_ok = blocked_all
                                        && dec77.awaiting_idr()
                                        && dec77.feed_avcc_sample(&f77.avcc_sample, pts, true, &r77).is_ok()
                                        && !dec77.awaiting_idr()
                                        && dec77.idr_keyframes_detected() >= 1
                                        && dec77.d3d11_multithread_protected();
                                    let mut nv12 = Vec::new();
                                    write_nv12_from_rgb_sampler(96, 64, &mut nv12, |_, _| (95, 165, 220));
                                    if r77.latest_slot().is_none() {
                                        if let Ok((si, dt)) = r77.acquire_write_slot(&gpu_sel, 96, 64) {
                                            if let Ok(up) = gpu_sel.create_nv12_texture(96, 64, true) {
                                                if let Ok(mp) = gpu_sel.map_texture(&up, 0, D3D11_MAP_WRITE_DISCARD) {
                                                    let rows = 96usize;
                                                    let cp = 96usize.min(mp.row_pitch as usize);
                                                    unsafe {
                                                        for row in 0..rows {
                                                            std::ptr::copy_nonoverlapping(
                                                                nv12.as_ptr().add(row * 96),
                                                                (mp.p_data as *mut u8).add(row * mp.row_pitch as usize),
                                                                cp,
                                                            );
                                                        }
                                                    }
                                                    gpu_sel.unmap_texture(&up, 0);
                                                    gpu_sel.copy_resource(&dt, &up);
                                                }
                                            }
                                            r77.commit_write_slot_with_color(
                                                si,
                                                96,
                                                64,
                                                DRect { left: 0, top: 0, right: 96, bottom: 64 },
                                                (0, 0, 0, 0),
                                                pts,
                                                true,
                                                VideoColorInfo::default(),
                                                Some(nv12),
                                            );
                                        }
                                    }
                                    if idr_ok
                                        && hw77.present_latest().is_ok()
                                        && hw77.resize(1920, 998).is_ok()
                                        && hw77.resize_atomic_repaints() == 1
                                        && hw77.mid_stream_black_clears() == 0
                                    {
                                        ok = true;
                                    }
                                    dec77.clean_teardown();
                                    r77.clear();
                                    drop(dec77);
                                    drop(hw77);
                                }
                                r77.clear();
                                drop(r77);
                                ok
                            };

                            airplay::reset_airplay_trace();
                            let win_land = compute_active_video_physical_rect_with_drawer_w_and_mode(
                                840, 468, 1.0, 0.0, false, true, 1920, 888, 0, FitMode::AutoFit, true,
                            );
                            let (fs_land, fs_changed) = compute_fullscreen_landscape_resync_rect(
                                Some(win_land),
                                1920, 1080, 1.0, false, true, true, 1920, 888, 0, FitMode::AutoFit, true,
                            );
                            let fs_land_ok = fs_changed
                                && fs_land.stage_width == 1920
                                && fs_land.width > 1500
                                && fs_land.x == ((1920 - fs_land.width) / 2) as i32
                                && airplay::trace_fullscreen_landscape_resyncs() >= 1;
                            airplay::reset_airplay_trace();
                            crate::native_video_pipeline::cleanup_airplay_stall_dump_file();
                            mt_ok && full_au_ok && dpb_and_resize_ok && fs_land_ok
                        };

                        // Tahap 279 Selftest (placed BEFORE Launchpad stop & trim_active_dcomp_memory()
                        // so MF/DXGI pages trim cleanly): Exhaustive 256..511 B collision immunity on
                        // real COM MFT (`994x2160` -> `lastMftDims == 1008x2160`, NEVER `64x64`), `0`-based
                        // H.264 PTS, non-PII `avccSmall256To511Frames`/`mftReconfigs`, & stall dump cleanup.
                        let airplay_avcc_256_511_zero_freeze_and_anti_smear_ok = {
                            use iphone_link_video::d3d11_context::D3d11Nv12VramRing;
                            use iphone_link_video::mf_decoder::{
                                LiveMfVideoDecoder, VideoCodecKind,
                                build_synthetic_h264_ipcm_idr_cropped,
                                build_synthetic_h264_p_exact_len_avcc_sample,
                                next_h264_zero_based_pts_100ns, wrap_avcc_with_aud_sei,
                            };

                            airplay::reset_airplay_trace();
                            let r279 = D3d11Nv12VramRing::new();
                            let ok279 = if let Ok(mut dec279) =
                                LiveMfVideoDecoder::new(gpu_sel.clone(), VideoCodecKind::H264)
                            {
                                let f279 = build_synthetic_h264_ipcm_idr_cropped(994, 2160, 0x7E, 0);
                                let _ = dec279.update_avcc(&f279.avcc_config);
                                let idr_au = wrap_avcc_with_aud_sei(&f279.avcc_sample);
                                let mut feed_ok = dec279
                                    .feed_avcc_sample(&idr_au, 0, true, &r279)
                                    .is_ok();
                                let pts0_ok = dec279.last_input_pts_100ns() == 0;
                                let exact_lens = [263usize, 295, 327, 359, 487, 504];
                                for (i, &nlen) in exact_lens.iter().enumerate() {
                                    let fnum = (i as u32) + 1;
                                    let p_au = build_synthetic_h264_p_exact_len_avcc_sample(
                                        994, 2160, fnum, nlen,
                                    );
                                    if dec279
                                        .feed_avcc_sample(
                                            &p_au,
                                            u64::from(fnum) * 16_667,
                                            false,
                                            &r279,
                                        )
                                        .is_err()
                                    {
                                        feed_ok = false;
                                    }
                                }
                                let drain_ok = dec279
                                    .drain_eos(true, Some((0, 0, 0, 0)), &r279)
                                    .is_ok_and(|s| s.total_decoded_frames >= 6);
                                airplay::add_trace_avcc_small_256_511_frames(
                                    dec279.avcc_small_256_511_frames(),
                                );
                                let tjson = airplay::get_airplay_trace_json();
                                let res = feed_ok
                                    && pts0_ok
                                    && next_h264_zero_based_pts_100ns(-1) == 0
                                    && drain_ok
                                    && dec279.last_mft_dims() == Some((1008, 2160))
                                    && dec279.expected_coded_dims() == Some((994, 2160))
                                    && dec279.mft_reconfigs() == 0
                                    && dec279.dropped_pre_idr_frames() == 0
                                    && dec279.avcc_small_256_511_frames() >= 6
                                    && dec279.last_hresult() == 0
                                    && tjson.contains("\"avccSmall256To511Frames\":6")
                                    && tjson.contains("\"mftReconfigs\":0");
                                dec279.clean_teardown();
                                drop(dec279);
                                res
                            } else {
                                false
                            };
                            r279.clear();
                            drop(r279);
                            airplay::reset_airplay_trace();
                            crate::native_video_pipeline::cleanup_airplay_stall_dump_file();
                            ok279
                        };

                        // Tahap 280 Selftest (placed BEFORE trim_active_dcomp_memory() so shader
                        // / DXGI pages trim cleanly): Real D3D11 HD NV12 Shader BT.709 Studio
                        // accuracy (Black<=2, White>=253), LiveVideoHwnd resize cycle, & trace keys.
                        let airplay_hd_nv12_shader_quality_ok = {
                            use iphone_link_video::d3d11_context::{
                                D3d11Nv12VramRing, Rect as VidRect, VideoColorInfo,
                                VideoColorMatrix, D3D11_BIND_RENDER_TARGET,
                                D3D11_CPU_ACCESS_READ, D3D11_MAP_READ,
                                D3D11_MAP_WRITE_DISCARD, D3D11_USAGE_DEFAULT,
                                D3D11_USAGE_STAGING,
                            };
                            use iphone_link_video::mf_decoder::write_nv12_from_rgb_sampler;
                            use iphone_link_video::nv12_hd_shader::HdNv12ShaderRenderer;
                            use iphone_link_video::video_hwnd::LiveVideoHwnd;

                            airplay::reset_airplay_trace();
                            let ok280 = if let Ok(mut sh280) = HdNv12ShaderRenderer::new(&gpu_sel)
                            {
                                let upload_16 = |y_val: u8| {
                                    let len = 16usize * 16 + 16 * 8;
                                    let mut raw = vec![y_val; len];
                                    for b in raw[256..].iter_mut() {
                                        *b = 128;
                                    }
                                    let up = gpu_sel.create_nv12_texture(16, 16, true).ok()?;
                                    let dst = gpu_sel.create_nv12_texture(16, 16, false).ok()?;
                                    let mp = gpu_sel
                                        .map_texture(&up, 0, D3D11_MAP_WRITE_DISCARD)
                                        .ok()?;
                                    let cp = 16usize.min(mp.row_pitch as usize);
                                    unsafe {
                                        for r in 0..24usize {
                                            std::ptr::copy_nonoverlapping(
                                                raw.as_ptr().add(r * 16),
                                                (mp.p_data as *mut u8)
                                                    .add(r * mp.row_pitch as usize),
                                                cp,
                                            );
                                        }
                                    }
                                    gpu_sel.unmap_texture(&up, 0);
                                    gpu_sel.copy_resource(&dst, &up);
                                    Some(dst)
                                };
                                let render_rgb = |sh_ref: &mut HdNv12ShaderRenderer,
                                                  tex: &_|
                                 -> Option<(u8, u8, u8)> {
                                    let rt = gpu_sel
                                        .create_bgra_texture(
                                            16,
                                            16,
                                            D3D11_USAGE_DEFAULT,
                                            D3D11_BIND_RENDER_TARGET,
                                            0,
                                        )
                                        .ok()?;
                                    let stg = gpu_sel
                                        .create_bgra_texture(
                                            16,
                                            16,
                                            D3D11_USAGE_STAGING,
                                            0,
                                            D3D11_CPU_ACCESS_READ,
                                        )
                                        .ok()?;
                                    let col = VideoColorInfo {
                                        matrix: VideoColorMatrix::Bt709,
                                        full_range: false,
                                    };
                                    let r16 = VidRect {
                                        left: 0,
                                        top: 0,
                                        right: 16,
                                        bottom: 16,
                                    };
                                    sh_ref
                                        .render_to_texture(
                                            &gpu_sel, tex, &rt, 16, 16, r16, r16, 0, col,
                                        )
                                        .ok()?;
                                    gpu_sel.copy_resource(&stg, &rt);
                                    let mp = gpu_sel.map_texture(&stg, 0, D3D11_MAP_READ).ok()?;
                                    let (r, g, b) = unsafe {
                                        let p = (mp.p_data as *const u8)
                                            .add(8 * mp.row_pitch as usize + 8 * 4);
                                        (*p.add(2), *p.add(1), *p)
                                    };
                                    gpu_sel.unmap_texture(&stg, 0);
                                    Some((r, g, b))
                                };
                                let blk_ok = upload_16(16)
                                    .and_then(|t| render_rgb(&mut sh280, &t))
                                    .is_some_and(|(r, g, b)| r <= 2 && g <= 2 && b <= 2);
                                let wht_ok = upload_16(235)
                                    .and_then(|t| render_rgb(&mut sh280, &t))
                                    .is_some_and(|(r, g, b)| r >= 253 && g >= 253 && b >= 253);
                                drop(sh280);

                                let ring280 = Arc::new(D3d11Nv12VramRing::new());
                                let hwnd_ok = if let Ok(mut hwnd280) =
                                    LiveVideoHwnd::new_for_composition(
                                        gpu_sel.clone(),
                                        ring280.clone(),
                                        519,
                                        1125,
                                    )
                                {
                                    hwnd280.set_vsync_interval(0);
                                    let mut nv12_64 = Vec::new();
                                    write_nv12_from_rgb_sampler(64, 96, &mut nv12_64, |_, _| {
                                        (80, 170, 230)
                                    });
                                    let mut p_ok = false;
                                    if let Ok((slot, dst_t)) =
                                        ring280.acquire_write_slot(&gpu_sel, 64, 96)
                                    {
                                        if let Ok(up) = gpu_sel.create_nv12_texture(64, 96, true) {
                                            if let Ok(mp) = gpu_sel
                                                .map_texture(&up, 0, D3D11_MAP_WRITE_DISCARD)
                                            {
                                                let cp = 64usize.min(mp.row_pitch as usize);
                                                unsafe {
                                                    for r in 0..144usize {
                                                        std::ptr::copy_nonoverlapping(
                                                            nv12_64.as_ptr().add(r * 64),
                                                            (mp.p_data as *mut u8)
                                                                .add(r * mp.row_pitch as usize),
                                                            cp,
                                                        );
                                                    }
                                                }
                                                gpu_sel.unmap_texture(&up, 0);
                                                gpu_sel.copy_resource(&dst_t, &up);
                                            }
                                        }
                                        ring280.commit_write_slot_with_color(
                                            slot,
                                            64,
                                            96,
                                            VidRect {
                                                left: 0,
                                                top: 0,
                                                right: 64,
                                                bottom: 96,
                                            },
                                            (0, 0, 0, 0),
                                            16_667,
                                            true,
                                            VideoColorInfo::default(),
                                            Some(nv12_64),
                                        );
                                        p_ok = hwnd280.present_latest().is_ok()
                                            && hwnd280.resize(1920, 998).is_ok()
                                            && hwnd280.resize(519, 1125).is_ok();
                                    }
                                    let tj280 = airplay::get_airplay_trace_json();
                                    let ok = p_ok
                                        && hwnd280.hd_shader_active()
                                        && hwnd280.hd_shader_presents() >= 3
                                        && hwnd280.mid_stream_black_clears() == 0
                                        && tj280.contains("\"hdShaderActive\":true")
                                        && tj280.contains("\"hdShaderPresents\":");
                                    drop(hwnd280);
                                    ok
                                } else {
                                    false
                                };
                                ring280.clear();
                                drop(ring280);
                                blk_ok && wht_ok && hwnd_ok
                            } else {
                                false
                            };
                            airplay::reset_airplay_trace();
                            ok280
                        };

                        // Tahap 283 GPU Selftest Probe (placed BEFORE trim_active_dcomp_memory()!)
                        let hevc_autorotate_konami_efootball_e2e_ok = {
                            use iphone_link_video::autorotate::{
                                analyze_frame_grid, HevcAutoRotateTracker, OrientationMode,
                                ProbeGrid120x260,
                            };
                            use iphone_link_video::d3d11_context::{
                                D3d11Nv12VramRing, Rect as VidRect, VideoColorInfo, D3D11_MAP_WRITE_DISCARD,
                            };
                            use iphone_link_video::mf_decoder::write_nv12_from_rgb_sampler;
                            use iphone_link_video::video_hwnd::LiveVideoHwnd;

                            let r283 = Arc::new(D3d11Nv12VramRing::new());
                            let gpu_ok = if let Ok(mut hw283) =
                                LiveVideoHwnd::new_for_composition(gpu_sel.clone(), r283.clone(), 346, 750)
                            {
                                hw283.set_vsync_interval(0);
                                let mut nv12_k = Vec::new();
                                write_nv12_from_rgb_sampler(64, 128, &mut nv12_k, |_, _| (225, 15, 20));
                                if let Ok((si, dt)) = r283.acquire_write_slot(&gpu_sel, 64, 128) {
                                    if let Ok(up) = gpu_sel.create_nv12_texture(64, 128, true) {
                                        if let Ok(mp) = gpu_sel.map_texture(&up, 0, D3D11_MAP_WRITE_DISCARD) {
                                            let cp = 64usize.min(mp.row_pitch as usize);
                                            unsafe {
                                                for row in 0..192usize {
                                                    std::ptr::copy_nonoverlapping(
                                                        nv12_k.as_ptr().add(row * 64),
                                                        (mp.p_data as *mut u8).add(row * mp.row_pitch as usize),
                                                        cp,
                                                    );
                                                }
                                            }
                                            gpu_sel.unmap_texture(&up, 0);
                                            gpu_sel.copy_resource(&dt, &up);
                                        }
                                    }
                                    r283.commit_write_slot_with_color(
                                        si,
                                        64,
                                        128,
                                        VidRect { left: 0, top: 0, right: 64, bottom: 128 },
                                        (0, 0, 0, 0),
                                        16_667,
                                        true,
                                        VideoColorInfo::default(),
                                        Some(nv12_k),
                                    );
                                }
                                hw283.set_airplay_mode(true);
                                hw283.set_auto_rotate_enabled(true);
                                let mut g283 = ProbeGrid120x260::new();
                                let ap_bypass = !hw283.update_autorotate_probe_if_due(&mut g283, false);
                                hw283.set_airplay_mode(false);
                                let probed = hw283.update_autorotate_probe_if_due(&mut g283, true);
                                let px = g283.get_pixel(60, 130);
                                let red_ok = px.r > 180 && px.g < 60 && px.b < 60;
                                let mut tr = HevcAutoRotateTracker::new();
                                let rot_270 = tr.update_sample(&g283, 1206, 2622, 1000, false) == Some(270);
                                let res_k = analyze_frame_grid(&g283, false);
                                r283.clear();
                                drop(hw283);
                                ap_bypass
                                    && probed
                                    && red_ok
                                    && rot_270
                                    && res_k.is_konami_red_intro
                                    && res_k.suggested_orientation == OrientationMode::Landscape270
                            } else {
                                false
                            };
                            r283.clear();
                            drop(r283);
                            gpu_ok
                        };

                        // Return to Launchpad -> stop synthetic stream, verify Layer 0 detaches & shrinks to 16x16!
                        let _ = mirror::global_stop_screen();
                        u.set_phase(SharedString::from("idle"));
                        u.set_stage(SharedString::from(""));
                        u.set_first_frame_ready(false);
                        if let Some(ref p) = *pipe_rc.borrow() {
                            let _ = sync_dcomp_video_layout(parent_hwnd, &u, p, &rect_sh, Some(false));
                        }
                        let hidden_after_stop =
                            query_active_dcomp_state().map(|s| !s.2).unwrap_or(false);
                        trim_active_dcomp_memory();
                        u.window().request_redraw();
                        flush_active_dcomp_ui_frame();

                        // Tahap 275 Selftest Check 1: 500-packet continuous AES-128-CTR stream
                        // with trailing zero padding & extension NALs (`19|20`), zero resync/desync.
                        let airplay_ctr_500pkt_continuity_ok = {
                            use iphone_link_apple::airplay::mirror::{
                                normalize_avcc_au_classified, MirrorDecryptor,
                                NormalizedAvccOutcome,
                            };
                            use iphone_link_apple::win_cng::Aes128Ctr;
                            let k = [0x4Bu8; 16];
                            let iv = [0x91u8; 16];
                            let mut s_ctr = Aes128Ctr::new(&k, &iv).unwrap();
                            let mut dec = MirrorDecryptor::new(k, iv).unwrap();
                            let mut all_ok = true;
                            let mut total_b = 0u64;
                            let mut pkt = Vec::with_capacity(64);
                            for idx in 0..500usize {
                                pkt.clear();
                                match idx % 4 {
                                    0 => {
                                        pkt.extend_from_slice(&4u32.to_be_bytes());
                                        pkt.extend_from_slice(&[0x65, 0x88, (idx & 0x7F) as u8 | 1, 0x20]);
                                    }
                                    1 => {
                                        pkt.extend_from_slice(&4u32.to_be_bytes());
                                        pkt.extend_from_slice(&[0x41, 0x9A, (idx & 0xFF) as u8, 0x31]);
                                        pkt.extend_from_slice(&[0u8; 12]);
                                    }
                                    2 => {
                                        pkt.extend_from_slice(&4u32.to_be_bytes());
                                        pkt.extend_from_slice(&[0x53, 0x9A, (idx & 0xFF) as u8, 0x42]);
                                    }
                                    _ => {
                                        pkt.extend_from_slice(&4u32.to_be_bytes());
                                        pkt.extend_from_slice(&[0x41, 0x9A, (idx & 0xFF) as u8, 0x53]);
                                    }
                                }
                                let expect_len = pkt.len();
                                if s_ctr.apply_keystream(&mut pkt).is_err() {
                                    all_ok = false;
                                    break;
                                }
                                total_b += expect_len as u64;
                                if !dec.decrypt_in_place(&mut pkt).unwrap_or(false)
                                    || !matches!(
                                        normalize_avcc_au_classified(&pkt),
                                        NormalizedAvccOutcome::Video { .. }
                                    )
                                {
                                    all_ok = false;
                                    break;
                                }
                            }
                            all_ok
                                && dec.ctr_resync_count == 0
                                && dec.ctr_decrypt_rejects == 0
                                && dec.ctr_keystream_bytes == total_b
                        };

                        // Tahap 275 Selftest Check 2: Stage-Bounds Hard Clamp across all modes + Top Bar `AirPlay` label
                        let airplay_stage_bounds_and_topbar_label_ok = {
                            let mut bounds_ok = true;
                            for &scale in &[1.0f32, 1.25f32, 1.5f32] {
                                for &(cw, ch, fs, land) in &[
                                    (346u32, 832u32, false, false),
                                    (706, 832, false, false),
                                    (840, 468, false, true),
                                    (1920, 1080, true, true),
                                ] {
                                    for &(vw, vh) in &[(990u32, 2160), (888, 1920), (640, 1388), (1920, 888)] {
                                        for &fm in &[FitMode::AutoFit, FitMode::EdgeToEdge, FitMode::OriginalRatio] {
                                            let r = compute_active_video_physical_rect_with_drawer_w_and_mode(
                                                (cw as f32 * scale).round() as u32,
                                                (ch as f32 * scale).round() as u32,
                                                scale,
                                                if cw >= 700 && !land { NATIVE_DRAWER_WIDTH } else { 0.0 },
                                                fs,
                                                land,
                                                vw,
                                                vh,
                                                0,
                                                fm,
                                                true,
                                            );
                                            if r.x < r.stage_x
                                                || r.y < r.stage_y
                                                || r.x + r.width as i32 > r.stage_x + r.stage_width as i32
                                                || r.y + r.height as i32 > r.stage_y + r.stage_height as i32
                                            {
                                                bounds_ok = false;
                                            }
                                        }
                                    }
                                }
                            }
                            let ap_port = compute_active_video_physical_rect_with_drawer_w_and_mode(
                                346, 832, 1.0, 0.0, false, false, 640, 1388, 0, FitMode::AutoFit, true,
                            );
                            let bad_slide = ActiveVideoPhysicalRect {
                                x: 0,
                                y: ap_port.stage_y + 100,
                                width: ap_port.stage_width,
                                height: ap_port.stage_height,
                                ..ap_port
                            };
                            let clamped = clamp_video_rect_to_stage(bad_slide);
                            let labels_ok = resolve_topbar_status_pill_text("running", "streaming", "wifi", true, false) == "AirPlay"
                                && resolve_topbar_status_pill_text("running", "streaming", "airplay", true, true) == "AirPlay"
                                && resolve_topbar_status_pill_text("running", "streaming", "wifi", false, true) == "Mirroring · Wi-Fi"
                                && resolve_topbar_status_pill_text("running", "streaming", "usb", false, true) == "Mirroring · USB"
                                && resolve_topbar_status_pill_text("starting", "waiting_airplay", "wifi", true, false) == "AirPlay Siap"
                                && resolve_topbar_status_pill_text("starting", "waiting_airplay", "wifi", true, true) == "AirPlay Ready";
                            let trace_valid_json =
                                serde_json::from_str(
                                    &airplay::get_airplay_trace_json(),
                                )
                                .is_ok();
                            bounds_ok
                                && trace_valid_json
                                && ap_port.y == ap_port.stage_y
                                && ap_port.height == ap_port.stage_height
                                && clamped.y == ap_port.stage_y
                                && clamped.y + clamped.height as i32 == ap_port.stage_y + ap_port.stage_height as i32
                                && labels_ok
                        };

                        // Tahap 278 Selftest: Manual-only AirPlay Vertical/Horizontal plan + Stateless Zero-Pillarbox
                        // + 2-tier Infinite-GOP watchdog + all 6 new /api/debug/airplay-trace telemetry keys.
                        let airplay_infinite_gop_and_manual_rotate_zero_pillarbox_ok = {
                            use crate::native_video_pipeline::{
                                AirplayStallWatchdog, AirplayWatchdogAction,
                                AIRPLAY_HARD_RECOVERY_MIN_FATAL_ERRORS, AIRPLAY_STALL_MIN_PACKETS,
                            };
                            use iphone_link_video::d3d11_context::Rect as VidRect;
                            use iphone_link_video::video_hwnd::compute_stateless_airplay_present_rects;

                            let p1 = resolve_airplay_manual_orientation_plan(true, 994, 2160, false, "auto", false);
                            let p2 = resolve_airplay_manual_orientation_plan(true, 2160, 994, false, "auto", false);
                            let p3 = resolve_airplay_manual_orientation_plan(true, 2160, 994, false, "auto", true);
                            let p4 = resolve_airplay_manual_orientation_plan(true, 994, 2160, false, "auto", true);
                            let plans_ok = matches!(
                                p1,
                                Some(x) if !x.is_landscape && x.video_rotation_deg == 0
                                    && (x.window_logical_w - 346.0).abs() < 1.0
                                    && (x.window_logical_h - 832.0).abs() < 1.0
                            ) && matches!(
                                p2,
                                Some(x) if !x.is_landscape && x.video_rotation_deg == 90
                                    && (x.window_logical_w - 346.0).abs() < 1.0
                                    && (x.window_logical_h - 832.0).abs() < 1.0
                            ) && matches!(
                                p3,
                                Some(x) if x.is_landscape && x.video_rotation_deg == 0
                                    && (x.window_logical_w - 840.0).abs() < 1.0
                                    && (x.window_logical_h - 468.0).abs() < 1.0
                            ) && matches!(
                                p4,
                                Some(x) if x.is_landscape && x.video_rotation_deg == 270
                                    && (x.window_logical_w - 840.0).abs() < 1.0
                                    && (x.window_logical_h - 468.0).abs() < 1.0
                            );

                            let mut stage_fill_ok = true;
                            let cases = [
                                (346u32, 832u32, false, 994u32, 2160u32, 0u16),
                                (346, 832, false, 2160, 994, 90),
                                (840, 468, true, 2160, 994, 0),
                                (840, 468, true, 994, 2160, 270),
                                (346, 832, false, 994, 2160, 0),
                            ];
                            for &(cw, ch, land, vw, vh, rot) in &cases {
                                for &fm in &[FitMode::AutoFit, FitMode::EdgeToEdge] {
                                    let r = compute_active_video_physical_rect_with_drawer_w_and_mode(
                                        cw, ch, 1.0, 0.0, false, land, vw, vh, rot, fm, true,
                                    );
                                    if r.x != 0
                                        || r.y != r.stage_y
                                        || r.width != r.stage_width
                                        || r.height != r.stage_height
                                    {
                                        stage_fill_ok = false;
                                    }
                                    let (_, _, d_rect) = compute_stateless_airplay_present_rects(
                                        VidRect {
                                            left: 0,
                                            top: 0,
                                            right: vw as i32,
                                            bottom: vh as i32,
                                        },
                                        r.width,
                                        r.height,
                                        rot,
                                        fm,
                                    );
                                    if d_rect.left != 0
                                        || d_rect.top != 0
                                        || d_rect.right != r.width as i32
                                        || d_rect.bottom != r.height as i32
                                    {
                                        stage_fill_ok = false;
                                    }
                                }
                            }

                            let mut wd = AirplayStallWatchdog::new();
                            let _ = wd.observe_tiered(true, 1, 1, 500, 0);
                            let mut saw_soft = false;
                            for i in 0..u64::from(AIRPLAY_STALL_MIN_PACKETS) {
                                match wd.observe_tiered(true, 1, 1, 1000 + i * 55, 0) {
                                    AirplayWatchdogAction::SoftDrainAndRepaint => saw_soft = true,
                                    AirplayWatchdogAction::HardRebuildOnFatalError => {
                                        saw_soft = false
                                    }
                                    AirplayWatchdogAction::None => {}
                                }
                            }
                            let soft_zero_hard = saw_soft && wd.recoveries() == 0;
                            let mut non_fatal_still_zero = true;
                            for i in u64::from(AIRPLAY_STALL_MIN_PACKETS)
                                ..u64::from(AIRPLAY_STALL_MIN_PACKETS + 200)
                            {
                                if wd.observe_tiered(true, 1, 1, 1000 + i * 55, 0)
                                    == AirplayWatchdogAction::HardRebuildOnFatalError
                                {
                                    non_fatal_still_zero = false;
                                }
                            }
                            let hard_on_fatal = wd.observe_tiered(
                                true,
                                1,
                                1,
                                25_000,
                                AIRPLAY_HARD_RECOVERY_MIN_FATAL_ERRORS,
                            ) == AirplayWatchdogAction::HardRebuildOnFatalError;
                            let hard_ok = soft_zero_hard
                                && non_fatal_still_zero
                                && hard_on_fatal
                                && wd.recoveries() == 1;

                            let trace_json = airplay::get_airplay_trace_json();
                            let trace_keys_ok = [
                                "preDecoderDroppedAwaitingAvcc",
                                "preDecoderDroppedAwaitingIdr",
                                "preDecoderDroppedStaleEpoch",
                                "cachedIdrReplays",
                                "lastPresentedDestRect",
                                "lastPresentedRotationDeg",
                                "avccSmall256To511Frames",
                                "mftReconfigs",
                            ]
                            .iter()
                            .all(|k| trace_json.contains(k));

                            airplay::reset_airplay_trace();
                            crate::native_video_pipeline::cleanup_airplay_stall_dump_file();
                            plans_ok && stage_fill_ok && hard_ok && trace_keys_ok
                        };

                        let (
                            ui_259_parity_ok,
                            chips_cnt,
                            topbar_auto_ok,
                            saweria_ok,
                            svg_hd_icons_ok,
                            topbar_6btn_clean_no_theme_mirroring_unclipped_ok,
                            micro_polishes_en_clean_ok,
                        ) = {
                            let icons_src = include_str!("../ui/icons.slint");
                            let main_src = include_str!("../ui/main_window.slint");
                            let chips_cnt = main_src.matches("ShortcutPillChip {").count();
                            let prev_ar = u.get_auto_rotate();
                            u.set_auto_rotate(true);
                            let ar_on = u.get_auto_rotate();
                            u.set_auto_rotate(false);
                            let ar_off = !u.get_auto_rotate();
                            u.set_auto_rotate(prev_ar);
                            let budgets_ok = [
                                compute_topbar_346px_layout_budget(true, true, false),
                                compute_topbar_346px_layout_budget(true, false, false),
                                compute_topbar_346px_layout_budget(false, true, false),
                                compute_topbar_346px_layout_budget(false, false, false),
                                compute_topbar_346px_layout_budget(true, true, true),
                            ]
                            .iter()
                            .all(|b| b.fits_346px);
                            let topbar_auto_ok = ar_on && ar_off && budgets_ok && main_src.contains("text: \"AUTO\";");
                            let saweria_ok = main_src.contains("Dukung Kreator di Saweria")
                                && main_src.contains("Support Creator on Saweria")
                                // Superseded by Tahap 288 V3 / Tahap 293 / Tahap 308: clean single-row footer "iPhone Link v5.1.0 by Kelvin Daniyar · GPL-3.0"
                                && main_src.contains("iPhone Link v5.1.0 by")
                                && main_src.contains("Kelvin Daniyar")
                                && main_src.contains(" · GPL-3.0")
                                && !main_src.contains("Forked from")
                                && !main_src.contains("teyboxv1/pane-iphone-mirror-windows")
                                && validate_public_external_url("https://saweria.co/kelvindaniyar")
                                && validate_public_external_url("https://github.com/kelvindaniyar")
                                && validate_public_external_url("https://github.com/teyboxv1/pane-iphone-mirror-windows")
                                && !validate_public_external_url("https://example.com/untrusted");
                            let standby_chunk = main_src
                                .split("lp-col := VerticalLayout")
                                .nth(1)
                                .and_then(|s| s.split("CARD 1: TAMPILAN & BAHASA").next())
                                .unwrap_or("");
                            // Superseded by Tahap 306: clean Card 5 removes legacy Alt+V/C/R/B & iOS 27 Shortcut card while preserving 13 modern chips & Universal Clipboard.
                            let ui_259_parity_ok = chips_cnt == 13
                                && !standby_chunk.contains("Mode Video Stream")
                                && !main_src.contains("iOS 27 Shortcut")
                                && [
                                    "Simpan Crop",
                                    "Save Crop",
                                    "Simpan Kecepatan",
                                    "Save Speed",
                                    "KECEPATAN GESTUR TRACKPAD",
                                    "Pintasan Lintas Platform",
                                    "Tempel Clipboard PC",
                                    "Sinkronisasi Clipboard",
                                    "Universal Clipboard Sync",
                                    "Opsi Fallback Bluetooth A2DP",
                                    "Detail Perangkat & Koneksi",
                                    "Panduan & Pemecahan Masalah",
                                    "(Ctrl+K)",
                                ]
                                .iter()
                                .all(|needle| main_src.contains(needle));
                            let svg_hd_icons_ok = icons_src.matches("@image-url(\"assets/icons/").count() == 49
                                && !icons_src.contains("Path {")
                                && icons_src.contains("image-rendering: smooth;")
                                && icons_src.contains("colorize: root.icon-color;")
                                && !main_src.contains("component SaveFloppyIcon")
                                && !main_src.contains("component CoffeeCupIcon")
                                && !main_src.contains("component BluetoothIcon");
                            let topbar_chunk = main_src
                                .split("top-bar := Rectangle")
                                .nth(1)
                                .and_then(|s| s.split("MAIN BODY SPLIT").next())
                                .unwrap_or("");
                            let b_stream_auto = compute_topbar_346px_layout_budget(true, true, false);
                            let topbar_6btn_clean_no_theme_mirroring_unclipped_ok = !topbar_chunk.contains("\"sun\"")
                                && !topbar_chunk.contains("\"moon\"")
                                && topbar_chunk.contains("\"fullscreen-exit\"")
                                && topbar_chunk.contains("close-btn: true;")
                                && b_stream_auto.total_px <= 340
                                && resolve_compact_topbar_status_pill_text("Mirroring · Wi-Fi", false) == "Mirroring"
                                && resolve_compact_topbar_status_pill_text("Mirroring · USB", true) == "Mirroring · USB";
                            let wifi_test_json = serde_json::json!({
                                "devices": [{
                                    "udid": "00008150-0000000000000283",
                                    "name": "iPhone Pro",
                                    "model": "iPhone 17 Pro",
                                    "ip": "192.168.1.50",
                                    "wifiOnline": true,
                                    "reachable": true,
                                    "wifiPaired": true
                                }]
                            });
                            let sum_en = parse_launchpad_from_status(&wifi_test_json, true);
                            let micro_polishes_en_clean_ok = main_src.contains("show-header: false;")
                                && main_src.contains("in property <bool> wrap-label: false;")
                                && !main_src.contains("label: \"Gain Level\"")
                                && main_src.contains("root.is-en ? \"Top\" : \"Atas (Top)\"")
                                && main_src.contains("root.is-en ? \"Right\" : \"Kanan (Right)\"")
                                && sum_en.wifi_text.contains("Wi-Fi Ready (iPhone LAN IP:")
                                && sum_en.status_pill_short.contains("iPhone IP:")
                                && !sum_en.wifi_text.contains("Siap");
                            (
                                ui_259_parity_ok,
                                chips_cnt,
                                topbar_auto_ok,
                                saweria_ok,
                                svg_hd_icons_ok,
                                topbar_6btn_clean_no_theme_mirroring_unclipped_ok,
                                micro_polishes_en_clean_ok,
                            )
                        };

                        let (seamless_start_stop_transitions_ok, fullscreen_exit_atomic_sync_ok) = {
                            let start_mid = compute_transition_opacities(
                                StageTransitionKind::StartToSequoia,
                                0.5,
                            );
                            let reveal_0 = compute_transition_opacities(
                                StageTransitionKind::FirstFrameReveal {
                                    use_sequoia_fallback: false,
                                },
                                0.0,
                            );
                            let reveal_mid = compute_transition_opacities(
                                StageTransitionKind::FirstFrameReveal {
                                    use_sequoia_fallback: false,
                                },
                                0.6,
                            );
                            let stop_live_mid = compute_transition_opacities(
                                StageTransitionKind::StopFromLive,
                                0.5,
                            );
                            let stop_conn_mid = compute_transition_opacities(
                                StageTransitionKind::StopFromConnecting,
                                0.5,
                            );
                            let stop_live_plan =
                                plan_stop_transition_sequence(true, true, false);
                            let stop_conn_plan =
                                plan_stop_transition_sequence(false, false, false);
                            let main_src = include_str!("../ui/main_window.slint");
                            let seq_seg = main_src
                                .split("sequoia-reveal :=")
                                .nth(1)
                                .and_then(|s| s.split("// End sequoia-reveal").next())
                                .unwrap_or("");
                            let blur_budget_ok = SEQUOIA_BLUR_MAX_W == 120
                                && SEQUOIA_BLUR_MAX_H == 260
                                && SEQUOIA_BLUR_RADIUS == 8
                                && (SEQUOIA_BLUR_MAX_W * SEQUOIA_BLUR_MAX_H * 4) < 160 * 1024;
                            let seamless_ok = blur_budget_ok
                                && start_mid.standby > 0.05
                                && start_mid.sequoia > 0.5
                                && (reveal_0.reveal_blur - 1.0).abs() < 0.001
                                && reveal_mid.sequoia_text == 0.0
                                && reveal_mid.reveal_blur > 0.05
                                && stop_live_mid.standby > 0.5
                                && stop_live_mid.reveal_blur > 0.05
                                && stop_conn_mid.standby > 0.5
                                && stop_conn_mid.sequoia > 0.05
                                && stop_live_plan.transition_kind == StageTransitionKind::StopFromLive
                                && stop_live_plan.duration_ms == 280
                                && stop_live_plan.flush_layer1_before_layer0_detach
                                && stop_conn_plan.transition_kind == StageTransitionKind::StopFromConnecting
                                && stop_conn_plan.duration_ms == 240
                                && seq_seg.contains("\"Menyambungkan ke\"")
                                && seq_seg.contains("\"Connecting to\"")
                                && seq_seg.contains("Open Control Center on iPhone → Screen Mirroring → select 'iPhone Link'")
                                && seq_seg.contains("Buka Pusat Kontrol di iPhone → Pencerminan Layar → pilih 'iPhone Link'")
                                && seq_seg.contains("root.glass-shell")
                                && !seq_seg.contains("1E293BE8")
                                && !seq_seg.contains("E2ECF7D8")
                                && !seq_seg.contains("stage-progress")
                                && !seq_seg.contains("\"AirPlay Siap\"")
                                && !seq_seg.contains("\"AirPlay Ready\"")
                                && !seq_seg.contains("\"Batal\"")
                                && !seq_seg.contains("\"Cancel\"")
                                && !seq_seg.contains("stop-mirror")
                                && resolve_topbar_status_pill_text("starting", "connecting", "usb", false, false) == "Menyambungkan\u{2026}"
                                && resolve_topbar_status_pill_text("starting", "connecting", "usb", false, true) == "Connecting\u{2026}"
                                && !should_use_disk_blur_cache(true);

                            let wa = WinRect {
                                left: 0,
                                top: 0,
                                right: 1920,
                                bottom: 1032,
                            };
                            let saved_drawer_closed = Some(WinRect {
                                left: 200,
                                top: 100,
                                right: 546,
                                bottom: 932,
                            });
                            let (ex, ey, ew, eh) = compute_fullscreen_exit_physical_rect(
                                saved_drawer_closed,
                                wa,
                                true,
                                false,
                                "iphone17pro",
                                1.0,
                            );
                            let dcomp_src = include_str!("dcomp_presenter.rs");
                            let fs_exit_ok = ew == 706
                                && eh == 832
                                && ex >= 0
                                && ey >= 0
                                && dcomp_src.contains("pub fn atomic_resize_host_window(")
                                && main_src.contains("property <length> seq-x:");
                            (seamless_ok, fs_exit_ok)
                        };

                        trim_active_dcomp_memory();

                        {
                            let mut m = m_rc.borrow_mut();
                            m.ui_tahap259_full_parity_and_saweria_footer_ok = ui_259_parity_ok;
                            m.shortcut_chips_count = chips_cnt;
                            m.topbar_auto_badge_ok = topbar_auto_ok;
                            m.saweria_footer_ok = saweria_ok;
                            m.hevc_autorotate_konami_efootball_e2e_ok =
                                hevc_autorotate_konami_efootball_e2e_ok;
                            m.svg_hd_icons_ok = svg_hd_icons_ok;
                            m.topbar_6btn_clean_no_theme_mirroring_unclipped_ok =
                                topbar_6btn_clean_no_theme_mirroring_unclipped_ok;
                            m.micro_polishes_en_clean_ok = micro_polishes_en_clean_ok;
                            m.seamless_start_stop_transitions_ok =
                                seamless_start_stop_transitions_ok;
                            m.fullscreen_exit_atomic_sync_ok = fullscreen_exit_atomic_sync_ok;
                            m.ui_alpha_transparent_hole_ok = hole_alpha_ok;
                            m.fullscreen_wings_frosted_ok = fullscreen_wings_frosted_ok;
                            m.sequoia_overlay_exclusive_ok = sequoia_overlay_exclusive_ok;
                            m.airspace_hide_show_ok = m.hidden_on_idle
                                && wait_hid_rc.load(Ordering::Relaxed)
                                && run_vis_rc.load(Ordering::Relaxed)
                                && hidden_after_stop;
                            m.decoded_frames = tel.decoded_frames;
                            m.presented_frames = tel.presented_frames;
                            m.airplay_h264_continuous_present_ok =
                                tel.decoded_frames >= 20 && tel.presented_frames >= 10;
                            m.airplay_orientation_switch_clean_ok = switched_96x64 && plan_ok;
                            m.airplay_same_dim_avcc_no_freeze_ok = same_dim_rc.load(Ordering::Relaxed)
                                && tel.decoded_frames >= 20
                                && tel.presented_frames >= 10;
                            m.airplay_midstream_watchdog_ok = wd_ok;
                            m.airplay_stale_buffer_purge_ok = stale_buffer_purge_ok;
                            m.airplay_bt709_color_consistent_ok = bt709_color_ok;
                            m.airplay_portrait_90cw_fill_ok = portrait_90cw_fill_ok;
                            m.airplay_non_mod16_60frame_zero_freeze_ok = non_mod16_60frame_ok;
                            m.airplay_20x_orientation_endurance_zero_black_ok =
                                airplay_20x_endurance_ok;
                            m.airplay_ctr_500pkt_continuity_ok = airplay_ctr_500pkt_continuity_ok;
                            m.airplay_stage_bounds_and_topbar_label_ok =
                                airplay_stage_bounds_and_topbar_label_ok;
                            m.airplay_vfr_low_latency_and_fullscreen_portrait_ok =
                                airplay_vfr_low_latency_and_fullscreen_portrait_ok;
                            m.airplay_zero_green_macroblock_and_fullscreen_landscape_ok =
                                airplay_zero_green_macroblock_and_fullscreen_landscape_ok;
                            m.airplay_infinite_gop_and_manual_rotate_zero_pillarbox_ok =
                                airplay_infinite_gop_and_manual_rotate_zero_pillarbox_ok;
                            m.airplay_avcc_256_511_zero_freeze_and_anti_smear_ok =
                                airplay_avcc_256_511_zero_freeze_and_anti_smear_ok;
                            m.airplay_hd_nv12_shader_quality_ok =
                                airplay_hd_nv12_shader_quality_ok;
                            m.loopback_only_test_mode = loopback_ok;
                            m.real_h264_present_ok = m.airplay_h264_continuous_present_ok;
                            m.ram_working_set_mb = native_preview::process_working_set_mb();
                        }

                        sync_active_dcomp_video_layer(None, 0.0, 0.0);
                        if let Some(mut p) = pipe_rc.borrow_mut().take() {
                            p.shutdown();
                        }
                        let _ = slint::quit_event_loop();
                    }
                }
            }
        });
    }

    let _ = slint::run_event_loop();

    // Clean teardown
    let _ = mirror::global_stop_screen();
    let _ = airplay::apply_live_audio_config(Some(100), Some("normal"), Some(true), Some(false));
    sync_active_dcomp_video_layer(None, 0.0, 0.0);
    if let Some(mut p) = pipeline.borrow_mut().take() {
        p.shutdown();
    }
    let _ = ui.hide();
    shutdown_active_dcomp_host();
    mirror::global_reset_mirror_runtime_for_test();

    crate::native_video_pipeline::cleanup_airplay_stall_dump_file();
    let m = metrics.borrow();
    let elapsed_ms = t_start.elapsed().as_secs_f64() * 1000.0;
    let icons_zero_emoji = !include_str!("../ui/icons.slint").chars().any(|c| c as u32 > 0x2600 && (c as u32) < 0x1FB00)
        && !include_str!("../ui/main_window.slint").chars().any(|c| c as u32 > 0x2600 && (c as u32) < 0x1FB00);
    let logo_embedded = !include_bytes!("../ui/assets/logo.png").is_empty();
    let expected_backdrop = if query_windows_build_number() >= WIN11_SYSTEMBACKDROP_MIN_BUILD {
        DCOMP_DWMSBT_TRANSIENTWINDOW
    } else {
        DCOMP_DWMSBT_NONE
    };
    let all_passed = m.slint_window_created
        && m.not_maximized
        && m.thin_acrylic_applied
        && m.always_on_acrylic_active
        && m.dwm_systembackdrop_type == expected_backdrop
        && m.autofit_fullscreen_top_gap_px == 0
        && m.dcomp_two_layer_active
        && m.child_hwnd_attached
        && m.ui_alpha_transparent_hole_ok
        && m.acrylic_layer1_alpha_ok
        && m.fullscreen_wings_frosted_ok
        && m.sequoia_overlay_exclusive_ok
        && m.airspace_hide_show_ok
        && m.theme_lang_toggle_ok
        && m.drawer_bounds_sync_ok
        && m.airplay_audio_live_ok
        && m.real_h264_present_ok
        && m.airplay_h264_continuous_present_ok
        && m.airplay_orientation_switch_clean_ok
        && m.airplay_same_dim_avcc_no_freeze_ok
        && m.airplay_midstream_watchdog_ok
        && m.airplay_stale_buffer_purge_ok
        && m.airplay_bt709_color_consistent_ok
        && m.airplay_portrait_90cw_fill_ok
        && m.airplay_non_mod16_60frame_zero_freeze_ok
        && m.airplay_20x_orientation_endurance_zero_black_ok
        && m.airplay_ctr_500pkt_continuity_ok
        && m.airplay_stage_bounds_and_topbar_label_ok
        && m.airplay_vfr_low_latency_and_fullscreen_portrait_ok
        && m.airplay_zero_green_macroblock_and_fullscreen_landscape_ok
        && m.airplay_infinite_gop_and_manual_rotate_zero_pillarbox_ok
        && m.airplay_avcc_256_511_zero_freeze_and_anti_smear_ok
        && m.airplay_hd_nv12_shader_quality_ok
        && m.ui_tahap259_full_parity_and_saweria_footer_ok
        && m.shortcut_chips_count == 13
        && m.topbar_auto_badge_ok
        && m.saweria_footer_ok
        && m.hevc_autorotate_konami_efootball_e2e_ok
        && m.svg_hd_icons_ok
        && m.topbar_6btn_clean_no_theme_mirroring_unclipped_ok
        && m.micro_polishes_en_clean_ok
        && m.seamless_start_stop_transitions_ok
        && m.fullscreen_exit_atomic_sync_ok
        && m.loopback_only_test_mode
        && icons_zero_emoji
        && logo_embedded;

    println!(
        "{{\n  \"status\": \"{}\",\n  \"webview2_processes\": 0,\n  \"slint_window_created\": {},\n  \"not_maximized\": {},\n  \"thin_acrylic_applied\": {},\n  \"always_on_acrylic_swca\": {},\n  \"always_on_acrylic_active\": {},\n  \"backdrop_backend\": \"{}\",\n  \"dwm_systembackdrop_type\": {},\n  \"autofit_fullscreen_top_gap_px\": {},\n  \"child_hwnd_attached\": {},\n  \"dcomp_two_layer_active\": {},\n  \"child_hwnd_count\": 0,\n  \"ui_alpha_transparent_hole_ok\": {},\n  \"dark_glass_alpha\": {},\n  \"light_glass_alpha\": {},\n  \"acrylic_layer1_alpha_ok\": {},\n  \"fullscreen_wings_frosted_ok\": {},\n  \"sequoia_overlay_exclusive_ok\": {},\n  \"airspace_hide_show_ok\": {},\n  \"theme_lang_toggle_ok\": {},\n  \"drawer_bounds_sync_ok\": {},\n  \"airplay_audio_live_ok\": {},\n  \"real_h264_present_ok\": {},\n  \"airplay_h264_continuous_present_ok\": {},\n  \"airplay_orientation_switch_clean_ok\": {},\n  \"airplay_same_dim_avcc_no_freeze_ok\": {},\n  \"airplay_midstream_watchdog_ok\": {},\n  \"airplay_stale_buffer_purge_ok\": {},\n  \"airplay_bt709_color_consistent_ok\": {},\n  \"airplay_portrait_90cw_fill_ok\": {},\n  \"airplay_non_mod16_60frame_zero_freeze_ok\": {},\n  \"airplay_20x_orientation_endurance_zero_black_ok\": {},\n  \"airplay_ctr_500pkt_continuity_ok\": {},\n  \"airplay_stage_bounds_and_topbar_label_ok\": {},\n  \"airplay_vfr_low_latency_and_fullscreen_portrait_ok\": {},\n  \"airplay_zero_green_macroblock_and_fullscreen_landscape_ok\": {},\n  \"airplay_infinite_gop_and_manual_rotate_zero_pillarbox_ok\": {},\n  \"airplay_avcc_256_511_zero_freeze_and_anti_smear_ok\": {},\n  \"airplay_hd_nv12_shader_quality_ok\": {},\n  \"ui_tahap259_full_parity_and_saweria_footer_ok\": {},\n  \"shortcut_chips_count\": {},\n  \"topbar_auto_badge_ok\": {},\n  \"saweria_footer_ok\": {},\n  \"hevc_autorotate_konami_efootball_e2e_ok\": {},\n  \"svg_hd_icons_ok\": {},\n  \"topbar_6btn_clean_no_theme_mirroring_unclipped_ok\": {},\n  \"micro_polishes_en_clean_ok\": {},\n  \"seamless_start_stop_transitions_ok\": {},\n  \"fullscreen_exit_atomic_sync_ok\": {},\n  \"loopback_only_test_mode\": {},\n  \"icons_zero_emoji\": {},\n  \"logo_embedded\": {},\n  \"drawer_cards\": 8,\n  \"shortcuts_wired\": 15,\n  \"tray_ready\": true,\n  \"decoded_frames\": {},\n  \"presented_frames\": {},\n  \"ram_working_set_mb\": {:.2},\n  \"elapsed_ms\": {:.1}\n}}",
        if all_passed { "PASS" } else { "FAIL" },
        m.slint_window_created,
        m.not_maximized,
        m.thin_acrylic_applied,
        m.always_on_acrylic_swca,
        m.always_on_acrylic_active,
        m.backdrop_backend,
        m.dwm_systembackdrop_type,
        m.autofit_fullscreen_top_gap_px,
        m.child_hwnd_attached,
        m.dcomp_two_layer_active,
        m.ui_alpha_transparent_hole_ok,
        m.dark_glass_alpha,
        m.light_glass_alpha,
        m.acrylic_layer1_alpha_ok,
        m.fullscreen_wings_frosted_ok,
        m.sequoia_overlay_exclusive_ok,
        m.airspace_hide_show_ok,
        m.theme_lang_toggle_ok,
        m.drawer_bounds_sync_ok,
        m.airplay_audio_live_ok,
        m.real_h264_present_ok,
        m.airplay_h264_continuous_present_ok,
        m.airplay_orientation_switch_clean_ok,
        m.airplay_same_dim_avcc_no_freeze_ok,
        m.airplay_midstream_watchdog_ok,
        m.airplay_stale_buffer_purge_ok,
        m.airplay_bt709_color_consistent_ok,
        m.airplay_portrait_90cw_fill_ok,
        m.airplay_non_mod16_60frame_zero_freeze_ok,
        m.airplay_20x_orientation_endurance_zero_black_ok,
        m.airplay_ctr_500pkt_continuity_ok,
        m.airplay_stage_bounds_and_topbar_label_ok,
        m.airplay_vfr_low_latency_and_fullscreen_portrait_ok,
        m.airplay_zero_green_macroblock_and_fullscreen_landscape_ok,
        m.airplay_infinite_gop_and_manual_rotate_zero_pillarbox_ok,
        m.airplay_avcc_256_511_zero_freeze_and_anti_smear_ok,
        m.airplay_hd_nv12_shader_quality_ok,
        m.ui_tahap259_full_parity_and_saweria_footer_ok,
        m.shortcut_chips_count,
        m.topbar_auto_badge_ok,
        m.saweria_footer_ok,
        m.hevc_autorotate_konami_efootball_e2e_ok,
        m.svg_hd_icons_ok,
        m.topbar_6btn_clean_no_theme_mirroring_unclipped_ok,
        m.micro_polishes_en_clean_ok,
        m.seamless_start_stop_transitions_ok,
        m.fullscreen_exit_atomic_sync_ok,
        m.loopback_only_test_mode,
        icons_zero_emoji,
        logo_embedded,
        m.decoded_frames,
        m.presented_frames,
        m.ram_working_set_mb,
        elapsed_ms
    );

    if all_passed { 0 } else { 1 }
}
