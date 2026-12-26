//! The game's screens before the world (the title, the login, the server list,
//! character select) as the PC interface draws them, for the eye. Manual, no
//! server and no account: `EQOA_ISO` and `EQOA_OFFLINE_HUD_OUT` as the HUD's
//! fixtures have them.

use super::*;
use std::time::Duration;
use crate::pregame::{Pregame, Stage, host::Host};

#[test]
#[ignore = "manual offline GPU fixture: requires local disc and output directory"]
fn offline_pregame_png() {
    let out = std::path::PathBuf::from(std::env::var_os("EQOA_OFFLINE_HUD_OUT").expect("EQOA_OFFLINE_HUD_OUT is required"));
    let iso = std::env::var("EQOA_ISO").expect("absolute EQOA_ISO is required");
    for module in [crate::modules::Module::Client, crate::modules::Module::Support] {
        crate::modules::load_now(module, std::path::Path::new(&iso)).expect("real disc module");
    }
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&render::packed::device_descriptor(&adapter))).unwrap();
    let format = render::TARGET_FORMAT;
    let mut renderer = Renderer::new(&device, &queue, format);
    configure_world_renderer(&mut renderer, &device, &adapter);
    let size = (1920u32, 1027u32);
    let t = device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
    let depth = render::depth_view(&device, size.0, size.1);
    let mut host = Host::new(Pregame::new(None), 0);
    let mut now = 0;
    let mut run = |host: &mut Host, frames: usize, name: Option<&str>| {
        for k in 0..frames {
            now += 33;
            host.frame(&mut renderer, &device, &queue, format, size, now, true, None);
            std::thread::sleep(Duration::from_millis(if k % 4 == 0 { 10 } else { 2 }));
            if k + 1 < frames || name.is_none() {
                continue;
            }
            let target = t.create_view(&Default::default());
            let mut enc = device.create_command_encoder(&Default::default());
            image_finish(&mut renderer, false);
            let f = renderer.scale.targets(&device, &target, &depth, size);
            renderer.draw(&queue, &mut enc, &f.color, &f.depth, &render::View { clear: Vec3::ZERO, ..render::View::daylight(glam::Mat4::IDENTITY) }, &[]);
            let split = renderer.ui.as_ref().and_then(|u| u.split.map(|s| (s, u.quads.len())));
            match (split, host.pre.scene()) {
                (Some((s, n)), Some(scene)) => {
                    renderer.draw_ui(&device, &mut enc, &f.color, &f.depth, f.size, 0..s);
                    let [x, y, w, h] = crate::pregame::stage::viewport_pixels(f.size, scene.viewport);
                    let draws: Vec<render::Draw> = scene.models.iter().map(|&m| render::Draw::Model(m)).collect();
                    renderer.draw_viewport(&queue, &mut enc, &f.color, &f.depth, &scene.view, &draws, [x, y, w, h]);
                    renderer.draw_ui(&device, &mut enc, &f.color, &f.depth, f.size, s..n);
                }
                _ => renderer.draw_text(&device, &mut enc, &f.color, &f.depth, f.size),
            }
            renderer.scale.resolve(&mut enc, &target);
            queue.submit([enc.finish()]);
            let rgba = read_back(&device, &queue, &t);
            write_png(out.join(format!("pre-{}.png", name.unwrap())).to_str().unwrap(), size.0, size.1, &rgba).unwrap();
            eprintln!("shot {}: {}", name.unwrap(), host.pre.describe());
        }
    };
    let press = |host: &mut Host, k: i32| {
        host.key(k, true);
        host.key(k, false);
    };
    // the boot's pictures, the legal screen, the licence, to the title
    run(&mut host, 420, Some("boot"));
    for k in 0..6 {
        press(&mut host, 13);
        run(&mut host, 60, Some(&format!("title-{k}")));
        if host.pre.stage == Stage::Station {
            break;
        }
    }
    // a player's first time: the welcome over the title, gone through with the mouse, and the
    // title as it was after it
    host.pre.testing_title();
    *host.testing_welcome() = Some(Box::new(crate::extras::welcome::Welcome::first()));
    run(&mut host, 20, Some("welcome-0"));
    let at = |host: &mut Host, what: &str| host.testing_welcome().as_ref().expect("the welcome is up").testing_at(what);
    for step in 1..=5 {
        if step == 2 {
            let p = at(&mut host, "slate");
            host.click(p);
            host.release();
            assert_eq!(crate::settings::client().theme, crate::skin::stone::Theme::Slate);
        }
        if step == 3 {
            let (was, p) = (crate::settings::client().hud_scale, at(&mut host, "size"));
            host.click(p);
            host.drag_to([p[0] - 1.0, p[1]]);
            host.release();
            assert!(crate::settings::client().hud_scale > was);
        }
        run(&mut host, 6, Some(&format!("welcome-{step}b")));
        // the title under it hears nothing
        let p = at(&mut host, "next");
        host.click(p);
        host.release();
        run(&mut host, 6, None);
        assert_eq!(host.testing_welcome().is_some(), step < 5, "step {step}");
    }
    assert!(crate::settings::store_read("welcome.opt").is_some() && crate::settings::store_read("client.opt").is_some());
    run(&mut host, 10, Some("welcome-after"));
    crate::settings::testing::reset(false);
    crate::settings::set_ui_mode(true).unwrap();
    host.pre.testing_station();
    run(&mut host, 300, Some("station"));
    // the login filled in by the keys, the pointer on its button; a new account; a message
    for c in "vael".chars() {
        press(&mut host, c as i32);
        run(&mut host, 4, None);
    }
    press(&mut host, 9);
    run(&mut host, 4, None);
    for c in "secret".chars() {
        press(&mut host, c as i32);
        run(&mut host, 4, None);
    }
    host.pre.hover([320.0, 272.0]);
    run(&mut host, 4, Some("station-typed"));
    for _ in 0..3 {
        press(&mut host, 9);
        run(&mut host, 4, None);
    }
    press(&mut host, 13);
    run(&mut host, 60, Some("station-new-message"));
    press(&mut host, 13);
    run(&mut host, 60, Some("station-new"));
    press(&mut host, 27);
    run(&mut host, 60, None);
    press(&mut host, 27);
    run(&mut host, 60, Some("station-message"));
    press(&mut host, 27);
    run(&mut host, 60, None);
    for name in ["conn", "AcctMgmt", "CSPage"] {
        host.pre.testing_page(&format!("data/ui/{name}.xml"));
        run(&mut host, 30, Some(&format!("station-{name}")));
    }
    host.pre.testing_client(crate::pregame::client::Wnd::Server);
    run(&mut host, 240, Some("servers"));
    host.pre.testing_client(crate::pregame::client::Wnd::Select);
    run(&mut host, 200, Some("select"));
    crate::settings::testing::reset(false);
}
