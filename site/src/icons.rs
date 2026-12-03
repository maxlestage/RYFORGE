//! Line icons (24×24, stroked) and the RYFORGE logo, as active views: the same markup
//! on the server and in islands.

use paquets::prelude::*;

/// The stroke paths of an icon.
pub fn paths(name: &str) -> &'static [&'static str] {
    match name {
        "arrow" => &["M5 12h14", "m13 6 6 6-6 6"],
        "up" => &["M12 19V5", "m6 11 6-6 6 6"],
        "down" => &["M12 5v14", "m6 13 6 6 6-6"],
        "globe" => &[
            "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            "M3 12h18",
            "M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9S9.5 5.6 12 3z",
        ],
        "github" => &[
            "M9 19c-4.3 1.4-4.3-2.5-6-3m12 5v-3.5c0-1 .1-1.4-.5-2 2.8-.3 5.5-1.4 5.5-6a4.6 4.6 0 0 0-1.3-3.2 4.2 4.2 0 0 0-.1-3.2s-1.1-.3-3.5 1.3a12 12 0 0 0-6.2 0C6.5 2.8 5.4 3.1 5.4 3.1a4.2 4.2 0 0 0-.1 3.2A4.6 4.6 0 0 0 4 9.5c0 4.6 2.7 5.7 5.5 6-.6.6-.6 1.2-.5 2V21",
        ],
        "copy" => &["M9 9h11v11H9z", "M5 15H4V4h11v1"],
        "check" => &["m5 12.5 4.5 4.5L19 7"],
        "terminal" => &["m5 8 4 4-4 4", "M12 17h7"],
        "replay" => &["M4 4v6h6", "M5.5 15a7.5 7.5 0 1 0 1.3-8.3L4 10"],
        "radar" => &[
            "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z",
            "M12 16a4 4 0 1 0 0-8",
            "M12 12 18.5 5.5",
        ],
        "link" => &[
            "M10 14a4.5 4.5 0 0 0 6.4 0l3-3a4.5 4.5 0 0 0-6.4-6.4l-1 1",
            "M14 10a4.5 4.5 0 0 0-6.4 0l-3 3a4.5 4.5 0 0 0 6.4 6.4l1-1",
        ],
        "cpu" => &[
            "M7 7h10v10H7z",
            "M10 10h4v4h-4z",
            "M9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4",
        ],
        "db" => &[
            "M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3z",
            "M4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6",
            "M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3",
        ],
        "rocket" => &[
            "M5 16c-1.5 1.2-2 5-2 5s3.8-.5 5-2c.7-.8.7-2.1-.1-2.9A2.2 2.2 0 0 0 5 16z",
            "m12 15-3-3a22 22 0 0 1 2-4A13 13 0 0 1 22 2c0 2.7-.8 7.5-6 11a22 22 0 0 1-4 2z",
            "M9 12H4s.6-3 2-4c1.6-1.1 5 0 5 0",
            "M12 15v5s3-.6 4-2c1.1-1.6 0-5 0-5",
        ],
        "gauge" => &[
            "M4.5 18a9 9 0 1 1 15 0",
            "m12 13 4-5",
            "M12 14a1 1 0 1 0 0-2 1 1 0 0 0 0 2z",
        ],
        "plug" => &["M9 2v6M15 2v6", "M6 8h12v3a6 6 0 0 1-12 0z", "M12 17v5"],
        "box" => &[
            "M12 2.5 3.5 7v10l8.5 4.5 8.5-4.5V7z",
            "m3.5 7 8.5 4.5L20.5 7",
            "M12 11.5v10",
        ],
        "shield" => &[
            "M12 3 4 6v6c0 5 3.5 8 8 9 4.5-1 8-4 8-9V6z",
            "m9 12 2 2 4-4",
        ],
        "lock" => &["M6 11h12v10H6z", "M8.5 11V8a3.5 3.5 0 0 1 7 0v3"],
        "key" => &[
            "M8 15a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
            "M11.5 11H21",
            "M18 11v3M15 11v2",
        ],
        "file" => &["M14 3H6v18h12V7z", "M14 3v4h4", "m9 14 2 2 4-4"],
        "alert" => &["M12 3 2 20h20z", "M12 10v4", "M12 17.5v.01"],
        "scroll" => &[
            "M5 4h11v16H5z",
            "M8 8h5M8 12h5M8 16h3",
            "M16 7h3v12a1 1 0 0 1-1 1h-2",
        ],
        "layers" => &["m12 3 9 5-9 5-9-5z", "m3 13 9 5 9-5"],
        "cloud" => &["M7 19h10a4.5 4.5 0 0 0 .6-9A6.5 6.5 0 0 0 5.2 10.4 4.3 4.3 0 0 0 7 19z"],
        "flame" => &[
            "M12 22c4 0 7-2.8 7-7 0-5-4-7-5-12-2 3-6 5-6 10 0 0-2-1-2-4-1 2-1 3.5-1 6 0 4.2 3 7 7 7z",
        ],
        "hammer" => &["M14 6 5 15l4 4 9-9", "m13 3 8 8-2 2-8-8z"],
        "grid" => &[
            "M4 4h7v7H4z",
            "M13 4h7v7h-7z",
            "M4 13h7v7H4z",
            "M13 13h7v7h-7z",
        ],
        "chart" => &["M4 20V4", "M4 20h16", "M8 16v-4M12 16V8M16 16v-6"],
        "planet" => &[
            "M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0z",
            "M2.5 12c0-2.5 4.3-4.5 9.5-4.5s9.5 2 9.5 4.5-4.3 4.5-9.5 4.5-9.5-2-9.5-4.5z",
        ],
        "folder" => &["M3 6h6l2 2h10v11H3z"],
        "doc" => &["M14 3H6v18h12V7z", "M14 3v4h4", "M9 12h6M9 16h6"],
        "download" => &["M12 4v11", "m7 10 5 5 5-5", "M5 20h14"],
        "spark" => {
            &["M12 3c.8 4.5 2.5 6.2 7 7-4.5.8-6.2 2.5-7 7-.8-4.5-2.5-6.2-7-7 4.5-.8 6.2-2.5 7-7z"]
        }
        "git" => &[
            "M6 3v12",
            "M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
            "M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
            "M18 9a9 9 0 0 1-9 9",
        ],
        "heart" => &["M12 20s-7-4.4-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.6-7 10-7 10z"],
        _ => &[],
    }
}

/// An icon, sized by the CSS (`.icon`).
pub fn icon(name: &str) -> Element {
    svg()
        .class("icon")
        .attr("viewBox", "0 0 24 24")
        .attr("fill", "none")
        .attr("stroke", "currentColor")
        .attr("stroke-width", "1.7")
        .attr("stroke-linecap", "round")
        .attr("stroke-linejoin", "round")
        .attr("aria-hidden", "true")
        .children(paths(name).iter().map(|d| path().attr("d", *d)))
}

/// The hexagon of the logo.
pub const HEX: &str = "M32 3 57 17.5v29L32 61 7 46.5v-29z";
/// The flame inside it.
pub const FLAME: &str = "M32 13c3.6 6.7 11 10.7 11 20.4A11 11 0 0 1 21 33.4c0-4.9 2.5-8.4 5.1-10.6-.2 4 1.6 6.6 4.1 7.2-1-6.5.1-11.6 1.8-17z";
/// The anvil line under the flame.
pub const ANVIL: &str = "M21 50h22";

/// The logo: a hexagonal forge with a flame (the same drawing as
/// `public/assets/logo.svg`).
pub fn logo() -> Element {
    svg()
        .class("logo-mark")
        .attr("viewBox", "0 0 64 64")
        .attr("aria-hidden", "true")
        .child(
            defs().child(
                linear_gradient()
                    .id("rf-heat")
                    .attr("x1", "10")
                    .attr("y1", "4")
                    .attr("x2", "54")
                    .attr("y2", "60")
                    .attr("gradientUnits", "userSpaceOnUse")
                    .child(stop().attr("offset", "0").attr("stop-color", "#ffd166"))
                    .child(stop().attr("offset", ".5").attr("stop-color", "#ff7a1a"))
                    .child(stop().attr("offset", "1").attr("stop-color", "#e8361f")),
            ),
        )
        .child(
            path()
                .class("logo-mark__hex")
                .attr("d", HEX)
                .attr("fill", "#140d0a")
                .attr("stroke", "url(#rf-heat)")
                .attr("stroke-width", "4")
                .attr("stroke-linejoin", "round"),
        )
        .child(
            path()
                .class("logo-mark__flame")
                .attr("d", FLAME)
                .attr("fill", "url(#rf-heat)"),
        )
        .child(
            path()
                .attr("d", ANVIL)
                .attr("stroke", "url(#rf-heat)")
                .attr("stroke-width", "4")
                .attr("stroke-linecap", "round"),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_render() {
        let html = Node::from(icon("arrow")).render();
        assert!(html.starts_with("<svg class=\"icon\" viewBox=\"0 0 24 24\""));
        assert_eq!(html.matches("<path").count(), 2);
        assert!(paths("nope").is_empty());
        let logo = Node::from(logo()).render();
        assert!(logo.contains("linearGradient") && logo.contains("url(#rf-heat)"));
    }

    /// The logo file of `public/` is the same drawing as the logo of the pages.
    #[test]
    fn the_logo_file_matches() {
        let file = include_str!("../public/assets/logo.svg");
        for d in [HEX, FLAME, ANVIL] {
            assert!(file.contains(d), "{d} is missing from logo.svg");
        }
    }
}
