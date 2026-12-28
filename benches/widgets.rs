//! CPU-side frames including egui tessellation, independent of the window and GPU.
use bitrix_ui::*;
use cpu_time::ProcessTime;
use egui::{Context, RawInput, Ui, pos2};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::{
    alloc::System,
    hint::black_box,
    time::{Duration, Instant},
};

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

const RUNS: usize = 13;
const WARMUP: usize = 60;
const FRAMES: usize = 1600;
const ROWS: usize = 12;
const STEP: f64 = 1.0 / 60.0;

fn scene(ui: &mut Ui) {
    progress_in(ui, "send", square(), 0.76);
    for row in 0..ROWS {
        ui.push_id(row, |ui| {
            let y = 28.0 + row as f32 * 50.0;
            choice(
                ui,
                pos2(600., y),
                &mut true,
                "Location",
                ["Local", "Cloud"],
                [68., 68.],
            );
            switch(ui, pos2(675., y), &mut true, "Enabled");
            Control::new("tab", rect(710., y - 19., 250., 38.)).tabs(
                ui,
                &["Files", "People", "History"],
                &mut 1,
            );
        });
    }
}

fn frame(ctx: &Context, tick: usize) -> Duration {
    let output = ctx.run_ui(
        RawInput {
            screen_rect: Some(rect(0., 0., 1000., 680.)),
            time: Some(tick as f64 * STEP),
            ..Default::default()
        },
        scene,
    );
    black_box(ctx.tessellate(output.shapes, output.pixels_per_point));
    output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
}

fn main() {
    println!("run,frame_us,idle_repaints,allocations_per_frame,cpu_percent");
    for run in 1..=RUNS {
        let ctx = Context::default();
        fonts(&ctx);
        for n in 0..WARMUP {
            frame(&ctx, n);
        }
        let start = Instant::now();
        let cpu = ProcessTime::now();
        let region = Region::new(ALLOCATOR);
        for n in WARMUP..WARMUP + FRAMES {
            frame(&ctx, n);
        }
        let stats = region.change();
        let elapsed = start.elapsed().as_secs_f64();
        let load = 100. * cpu.elapsed().as_secs_f64() / elapsed;
        let allocations = stats.allocations as f64 / FRAMES as f64;
        // Allow only repaints requested by the last pass during a virtual second of idle.
        let mut delay = frame(&ctx, WARMUP + FRAMES);
        let mut idle = 0;
        let mut tick = 0;
        while delay != Duration::MAX {
            tick += (delay.as_secs_f64() / STEP).ceil().max(1.) as usize;
            if tick as f64 * STEP > 1.0 {
                break;
            }
            idle += 1;
            delay = frame(&ctx, WARMUP + FRAMES + tick);
        }
        let micros = elapsed * 1e6 / FRAMES as f64;
        println!("{run},{micros:.4},{idle},{allocations:.4},{load:.4}");
    }
}
