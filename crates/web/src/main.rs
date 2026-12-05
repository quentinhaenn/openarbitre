//! Browser entry of the local interface; native builds have nothing to run.

#[cfg(target_arch = "wasm32")]
mod browser;

fn main() {
    #[cfg(target_arch = "wasm32")]
    browser::mount();
}
