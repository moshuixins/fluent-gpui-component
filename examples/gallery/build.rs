//! 嵌入 Windows 应用清单。
//!
//! 这里必须自己嵌入:`gpui-base` 启用了 gpui-fast 的
//! `windows-manifest-provided-by-host` feature(它假设由 gpui-shell 提供清单),
//! 而 Cargo 的 feature 是并集 —— 结果 gpui-fast 不再嵌入清单。缺少清单的 exe
//! 在 Windows 上会加载失败(进程直接退出,退出码 127,没有任何输出)。
//!
//! 清单内容取自 gpui-fast 自带资源,启用 PerMonitorV2 DPI 感知与 SegmentHeap。

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let dir = std::path::Path::new("resources/windows");
        println!("cargo:rerun-if-changed={}", dir.join("gpui.rc").display());
        println!(
            "cargo:rerun-if-changed={}",
            dir.join("gpui.manifest.xml").display()
        );
        embed_resource::compile(dir.join("gpui.rc"), embed_resource::ParamsIncludeDirs([dir]))
            .manifest_required()
            .unwrap();
    }
}
