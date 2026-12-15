use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

/// Application assets, layered over GPUI Kit's bundled icon catalog.
///
/// Own icons (Solar via Iconify: Bold/Outline for crisp utility glyphs, Bold
/// Duotone for navigation and empty states) and brand marks (Simple Icons via
/// Iconify) take priority; anything else falls through to
/// `gpui_kit::assets::Assets`.
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if let Some(bytes) = own_asset(path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut items = gpui_kit::assets::Assets.list(path)?;
        let extra: &[&str] = match path {
            "icons" => &[
                "arrow-left.svg",
                "arrow-up-right.svg",
                "arrow-up.svg",
                "box-bold.svg",
                "box.svg",
                "check.svg",
                "chevron-down.svg",
                "chevron-right.svg",
                "circle-alert.svg",
                "circle-arrow-up.svg",
                "circle-check.svg",
                "circle-dot.svg",
                "clock.svg",
                "compass-bold.svg",
                "compass.svg",
                "copy.svg",
                "corner-down-left.svg",
                "cpu.svg",
                "download.svg",
                "external-link.svg",
                "file-code.svg",
                "file-cog.svg",
                "folder-open.svg",
                "git-branch.svg",
                "globe.svg",
                "hard-drive.svg",
                "history.svg",
                "info.svg",
                "layers.svg",
                "layout-dashboard.svg",
                "loader-circle.svg",
                "minus.svg",
                "moon.svg",
                "package.svg",
                "play.svg",
                "plus.svg",
                "power.svg",
                "refresh-cw.svg",
                "rotate-ccw.svg",
                "save.svg",
                "search.svg",
                "settings-2.svg",
                "shield-check.svg",
                "sliders-horizontal.svg",
                "sparkles.svg",
                "square.svg",
                "stethoscope-bold.svg",
                "stethoscope.svg",
                "sun.svg",
                "terminal.svg",
                "trash-2.svg",
                "triangle-alert.svg",
                "x.svg",
                "zap.svg",
            ],
            "brands" => &[
                "ansible.svg",
                "apachemaven.svg",
                "astro.svg",
                "bat.svg",
                "biome.svg",
                "bun.svg",
                "caddy.svg",
                "cmake.svg",
                "crystal.svg",
                "dart.svg",
                "deno.svg",
                "docker.svg",
                "dotnet.svg",
                "elixir.svg",
                "erlang.svg",
                "esbuild.svg",
                "eslint.svg",
                "flutter.svg",
                "flydotio.svg",
                "git.svg",
                "gnu.svg",
                "gnubash.svg",
                "go.svg",
                "googlecloud.svg",
                "gradle.svg",
                "haskell.svg",
                "helix.svg",
                "helm.svg",
                "hugo.svg",
                "julia.svg",
                "just.svg",
                "kotlin.svg",
                "kubernetes.svg",
                "llvm.svg",
                "lua.svg",
                "make.svg",
                "mongodb.svg",
                "mysql.svg",
                "neovim.svg",
                "nextdotjs.svg",
                "nginx.svg",
                "nim.svg",
                "nixos.svg",
                "nodedotjs.svg",
                "npm.svg",
                "ocaml.svg",
                "openjdk.svg",
                "openssl.svg",
                "opentofu.svg",
                "packer.svg",
                "perl.svg",
                "php.svg",
                "pnpm.svg",
                "podman.svg",
                "poetry.svg",
                "postgresql.svg",
                "prettier.svg",
                "python.svg",
                "r.svg",
                "redis.svg",
                "rolldown.svg",
                "ruby.svg",
                "rust.svg",
                "scala.svg",
                "sqlite.svg",
                "starship.svg",
                "swc.svg",
                "swift.svg",
                "task.svg",
                "terraform.svg",
                "turbo.svg",
                "typescript.svg",
                "uv.svg",
                "vagrant.svg",
                "vim.svg",
                "vite.svg",
                "webpack.svg",
                "yarn.svg",
                "zig.svg",
                "zsh.svg",
            ],
            _ => &[],
        };
        for name in extra {
            let name: SharedString = (*name).into();
            if !items.contains(&name) {
                items.push(name);
            }
        }
        Ok(items)
    }
}

fn own_asset(path: &str) -> Option<&'static [u8]> {
    match path {
        "app-icon-24.png" => {
            Some(include_bytes!(concat!("../assets/", "app-icon-24.png")).as_slice())
        }
        "app-icon-30.png" => {
            Some(include_bytes!(concat!("../assets/", "app-icon-30.png")).as_slice())
        }
        "app-icon-36.png" => {
            Some(include_bytes!(concat!("../assets/", "app-icon-36.png")).as_slice())
        }
        "app-icon-42.png" => {
            Some(include_bytes!(concat!("../assets/", "app-icon-42.png")).as_slice())
        }
        "app-icon-48.png" => {
            Some(include_bytes!(concat!("../assets/", "app-icon-48.png")).as_slice())
        }
        "app-icon-60.png" => {
            Some(include_bytes!(concat!("../assets/", "app-icon-60.png")).as_slice())
        }
        "app-icon-72.png" => {
            Some(include_bytes!(concat!("../assets/", "app-icon-72.png")).as_slice())
        }
        "app-icon.png" => Some(include_bytes!(concat!("../assets/", "app-icon.png")).as_slice()),
        "icons/arrow-left.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "arrow-left.svg")).as_slice())
        }
        "icons/arrow-up-right.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "arrow-up-right.svg")).as_slice())
        }
        "icons/arrow-up.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "arrow-up.svg")).as_slice())
        }
        "icons/box-bold.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "box-bold.svg")).as_slice())
        }
        "icons/box.svg" => Some(include_bytes!(concat!("../assets/icons/", "box.svg")).as_slice()),
        "icons/check.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "check.svg")).as_slice())
        }
        "icons/chevron-down.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "chevron-down.svg")).as_slice())
        }
        "icons/chevron-right.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "chevron-right.svg")).as_slice())
        }
        "icons/circle-alert.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "circle-alert.svg")).as_slice())
        }
        "icons/circle-arrow-up.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "circle-arrow-up.svg")).as_slice())
        }
        "icons/circle-check.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "circle-check.svg")).as_slice())
        }
        "icons/circle-dot.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "circle-dot.svg")).as_slice())
        }
        "icons/clock.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "clock.svg")).as_slice())
        }
        "icons/compass-bold.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "compass-bold.svg")).as_slice())
        }
        "icons/compass.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "compass.svg")).as_slice())
        }
        "icons/copy.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "copy.svg")).as_slice())
        }
        "icons/corner-down-left.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "corner-down-left.svg")).as_slice())
        }
        "icons/cpu.svg" => Some(include_bytes!(concat!("../assets/icons/", "cpu.svg")).as_slice()),
        "icons/download.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "download.svg")).as_slice())
        }
        "icons/external-link.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "external-link.svg")).as_slice())
        }
        "icons/file-code.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "file-code.svg")).as_slice())
        }
        "icons/file-cog.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "file-cog.svg")).as_slice())
        }
        "icons/folder-open.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "folder-open.svg")).as_slice())
        }
        "icons/git-branch.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "git-branch.svg")).as_slice())
        }
        "icons/globe.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "globe.svg")).as_slice())
        }
        "icons/hard-drive.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "hard-drive.svg")).as_slice())
        }
        "icons/history.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "history.svg")).as_slice())
        }
        "icons/info.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "info.svg")).as_slice())
        }
        "icons/layers.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "layers.svg")).as_slice())
        }
        "icons/layout-dashboard.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "layout-dashboard.svg")).as_slice())
        }
        "icons/loader-circle.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "loader-circle.svg")).as_slice())
        }
        "icons/minus.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "minus.svg")).as_slice())
        }
        "icons/moon.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "moon.svg")).as_slice())
        }
        "icons/package.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "package.svg")).as_slice())
        }
        "icons/play.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "play.svg")).as_slice())
        }
        "icons/plus.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "plus.svg")).as_slice())
        }
        "icons/power.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "power.svg")).as_slice())
        }
        "icons/refresh-cw.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "refresh-cw.svg")).as_slice())
        }
        "icons/rotate-ccw.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "rotate-ccw.svg")).as_slice())
        }
        "icons/save.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "save.svg")).as_slice())
        }
        "icons/search.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "search.svg")).as_slice())
        }
        "icons/settings-2.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "settings-2.svg")).as_slice())
        }
        "icons/shield-check.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "shield-check.svg")).as_slice())
        }
        "icons/sliders-horizontal.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "sliders-horizontal.svg")).as_slice())
        }
        "icons/sparkles.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "sparkles.svg")).as_slice())
        }
        "icons/square.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "square.svg")).as_slice())
        }
        "icons/stethoscope-bold.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "stethoscope-bold.svg")).as_slice())
        }
        "icons/stethoscope.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "stethoscope.svg")).as_slice())
        }
        "icons/sun.svg" => Some(include_bytes!(concat!("../assets/icons/", "sun.svg")).as_slice()),
        "icons/terminal.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "terminal.svg")).as_slice())
        }
        "icons/trash-2.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "trash-2.svg")).as_slice())
        }
        "icons/triangle-alert.svg" => {
            Some(include_bytes!(concat!("../assets/icons/", "triangle-alert.svg")).as_slice())
        }
        "icons/x.svg" => Some(include_bytes!(concat!("../assets/icons/", "x.svg")).as_slice()),
        "icons/zap.svg" => Some(include_bytes!(concat!("../assets/icons/", "zap.svg")).as_slice()),
        "brands/ansible.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "ansible.svg")).as_slice())
        }
        "brands/apachemaven.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "apachemaven.svg")).as_slice())
        }
        "brands/astro.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "astro.svg")).as_slice())
        }
        "brands/bat.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "bat.svg")).as_slice())
        }
        "brands/biome.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "biome.svg")).as_slice())
        }
        "brands/bun.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "bun.svg")).as_slice())
        }
        "brands/caddy.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "caddy.svg")).as_slice())
        }
        "brands/cmake.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "cmake.svg")).as_slice())
        }
        "brands/crystal.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "crystal.svg")).as_slice())
        }
        "brands/dart.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "dart.svg")).as_slice())
        }
        "brands/deno.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "deno.svg")).as_slice())
        }
        "brands/docker.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "docker.svg")).as_slice())
        }
        "brands/dotnet.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "dotnet.svg")).as_slice())
        }
        "brands/elixir.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "elixir.svg")).as_slice())
        }
        "brands/erlang.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "erlang.svg")).as_slice())
        }
        "brands/esbuild.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "esbuild.svg")).as_slice())
        }
        "brands/eslint.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "eslint.svg")).as_slice())
        }
        "brands/flutter.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "flutter.svg")).as_slice())
        }
        "brands/flydotio.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "flydotio.svg")).as_slice())
        }
        "brands/git.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "git.svg")).as_slice())
        }
        "brands/gnu.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "gnu.svg")).as_slice())
        }
        "brands/gnubash.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "gnubash.svg")).as_slice())
        }
        "brands/go.svg" => Some(include_bytes!(concat!("../assets/brands/", "go.svg")).as_slice()),
        "brands/googlecloud.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "googlecloud.svg")).as_slice())
        }
        "brands/gradle.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "gradle.svg")).as_slice())
        }
        "brands/haskell.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "haskell.svg")).as_slice())
        }
        "brands/helix.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "helix.svg")).as_slice())
        }
        "brands/helm.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "helm.svg")).as_slice())
        }
        "brands/hugo.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "hugo.svg")).as_slice())
        }
        "brands/julia.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "julia.svg")).as_slice())
        }
        "brands/just.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "just.svg")).as_slice())
        }
        "brands/kotlin.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "kotlin.svg")).as_slice())
        }
        "brands/kubernetes.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "kubernetes.svg")).as_slice())
        }
        "brands/llvm.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "llvm.svg")).as_slice())
        }
        "brands/lua.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "lua.svg")).as_slice())
        }
        "brands/make.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "make.svg")).as_slice())
        }
        "brands/mongodb.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "mongodb.svg")).as_slice())
        }
        "brands/mysql.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "mysql.svg")).as_slice())
        }
        "brands/neovim.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "neovim.svg")).as_slice())
        }
        "brands/nextdotjs.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "nextdotjs.svg")).as_slice())
        }
        "brands/nginx.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "nginx.svg")).as_slice())
        }
        "brands/nim.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "nim.svg")).as_slice())
        }
        "brands/nixos.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "nixos.svg")).as_slice())
        }
        "brands/nodedotjs.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "nodedotjs.svg")).as_slice())
        }
        "brands/npm.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "npm.svg")).as_slice())
        }
        "brands/ocaml.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "ocaml.svg")).as_slice())
        }
        "brands/openjdk.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "openjdk.svg")).as_slice())
        }
        "brands/openssl.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "openssl.svg")).as_slice())
        }
        "brands/opentofu.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "opentofu.svg")).as_slice())
        }
        "brands/packer.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "packer.svg")).as_slice())
        }
        "brands/perl.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "perl.svg")).as_slice())
        }
        "brands/php.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "php.svg")).as_slice())
        }
        "brands/pnpm.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "pnpm.svg")).as_slice())
        }
        "brands/podman.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "podman.svg")).as_slice())
        }
        "brands/poetry.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "poetry.svg")).as_slice())
        }
        "brands/postgresql.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "postgresql.svg")).as_slice())
        }
        "brands/prettier.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "prettier.svg")).as_slice())
        }
        "brands/python.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "python.svg")).as_slice())
        }
        "brands/r.svg" => Some(include_bytes!(concat!("../assets/brands/", "r.svg")).as_slice()),
        "brands/redis.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "redis.svg")).as_slice())
        }
        "brands/rolldown.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "rolldown.svg")).as_slice())
        }
        "brands/ruby.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "ruby.svg")).as_slice())
        }
        "brands/rust.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "rust.svg")).as_slice())
        }
        "brands/scala.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "scala.svg")).as_slice())
        }
        "brands/sqlite.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "sqlite.svg")).as_slice())
        }
        "brands/starship.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "starship.svg")).as_slice())
        }
        "brands/swc.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "swc.svg")).as_slice())
        }
        "brands/swift.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "swift.svg")).as_slice())
        }
        "brands/task.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "task.svg")).as_slice())
        }
        "brands/terraform.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "terraform.svg")).as_slice())
        }
        "brands/turbo.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "turbo.svg")).as_slice())
        }
        "brands/typescript.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "typescript.svg")).as_slice())
        }
        "brands/uv.svg" => Some(include_bytes!(concat!("../assets/brands/", "uv.svg")).as_slice()),
        "brands/vagrant.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "vagrant.svg")).as_slice())
        }
        "brands/vim.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "vim.svg")).as_slice())
        }
        "brands/vite.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "vite.svg")).as_slice())
        }
        "brands/webpack.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "webpack.svg")).as_slice())
        }
        "brands/yarn.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "yarn.svg")).as_slice())
        }
        "brands/zig.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "zig.svg")).as_slice())
        }
        "brands/zsh.svg" => {
            Some(include_bytes!(concat!("../assets/brands/", "zsh.svg")).as_slice())
        }
        _ => None,
    }
}
