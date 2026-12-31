//! `pictures <how many>`: a small window that makes so many pictures a second, and what the counter for games says of it.
//! With `other` behind it, the counter looks at a process that makes none, so there should be no number.
use smooth_platform::frames;
use std::time::{Duration, Instant};
use windows::core::w;
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

fn main() -> windows::core::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let wanted: u32 = a.get(1).and_then(|n| n.parse().ok()).unwrap_or(45);
    let other = a.get(2).is_some_and(|o| o == "other");
    unsafe {
        let h: HWND = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, w!("STATIC"), w!("Pictures"), WS_POPUP | WS_VISIBLE, 0, 0, 160, 90, None, None, None, None)?;
        let how = DXGI_SWAP_CHAIN_DESC {
            BufferDesc: DXGI_MODE_DESC { Width: 160, Height: 90, Format: DXGI_FORMAT_B8G8R8A8_UNORM, ..Default::default() },
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            OutputWindow: h,
            Windowed: true.into(),
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            ..Default::default()
        };
        let mut chain: Option<IDXGISwapChain> = None;
        D3D11CreateDeviceAndSwapChain(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), Default::default(), None, D3D11_SDK_VERSION, Some(&how), Some(&mut chain), None, None, None)?;
        let chain = chain.unwrap();
        println!("permission: {:?}", frames::permission());
        // The first process of Windows makes no pictures.
        frames::want(Some(if other { 4 } else { std::process::id() }));
        let (start, mut said) = (Instant::now(), 0);
        for n in 1u32.. {
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
            chain.Present(0, DXGI_PRESENT(0)).ok()?;
            let until = start + Duration::from_secs_f64(n as f64 / wanted as f64);
            std::thread::sleep(until.saturating_duration_since(Instant::now()));
            let s = start.elapsed().as_secs();
            if s > said {
                said = s;
                println!("{s} s: made {}, counted {:?}", (n as f64 / start.elapsed().as_secs_f64()).round(), frames::per_second());
            }
            if s >= 7 {
                break;
            }
        }
    }
    frames::want(None);
    std::thread::sleep(Duration::from_millis(600));
    Ok(())
}
