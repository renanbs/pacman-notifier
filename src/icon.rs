use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use ksni::Icon;

pub const RED: [u8; 3] = [0xd3, 0x2f, 0x2f];
pub const GREEN: [u8; 3] = [0x2f, 0xa4, 0x4f];
const EYE: [u8; 3] = [0x1b, 0x1b, 0x1b];

/// Mouth half-angle when hungry: 30°.
const MOUTH_OPEN: f64 = std::f64::consts::PI / 6.0;
/// Mouth half-angle when up to date: 15° (keeps Pac-Man identity).
const MOUTH_IDLE: f64 = std::f64::consts::PI / 12.0;
const ANIMATION_STEPS: u8 = 8;

const SIZES: [i32; 5] = [16, 22, 24, 32, 48];

/// 48px app icon shipped in the package; embedded so notifications show it
/// even when running from a build directory or with a minimal icon theme.
const NOTIFICATION_ICON_PNG: &[u8] =
    include_bytes!("../assets/hicolor/48x48/apps/pacman-notifier.png");

/// Path to a PNG of the app icon for desktop notifications.
///
/// The notification `icon` field is resolved through the icon theme, and the
/// `pacman-notifier` icon only exists once the package is installed. Writing
/// the embedded PNG to a runtime directory and passing its path works on any
/// desktop and icon theme.
pub fn notification_icon_path() -> Option<&'static Path> {
    static PATH: LazyLock<Option<PathBuf>> = LazyLock::new(|| {
        let base = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from))
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
            .unwrap_or_else(std::env::temp_dir);
        let dir = base.join("pacman-notifier");
        std::fs::create_dir_all(&dir).ok()?;
        let path = dir.join("notification-icon.png");
        std::fs::write(&path, NOTIFICATION_ICON_PNG).ok()?;
        Some(path)
    });
    PATH.as_deref()
}

/// Pac-Man icons: red with a wide mouth when updates are pending, green with a
/// nearly closed mouth when up to date. State is readable without relying on
/// color alone.
pub fn icons(has_updates: bool) -> &'static [Icon] {
    static RED_ICONS: LazyLock<Vec<Icon>> = LazyLock::new(|| render(RED, MOUTH_OPEN, true));
    static GREEN_ICONS: LazyLock<Vec<Icon>> = LazyLock::new(|| render(GREEN, MOUTH_IDLE, false));
    if has_updates {
        &RED_ICONS[..]
    } else {
        &GREEN_ICONS[..]
    }
}

/// One chomping frame, shown while a check is running.
pub fn checking_icons(has_updates: bool, phase: u8) -> Vec<Icon> {
    let color = if has_updates { RED } else { GREEN };
    render(color, chomp_angle(phase), false)
}

fn chomp_angle(phase: u8) -> f64 {
    let t = (phase % ANIMATION_STEPS) as f64 / ANIMATION_STEPS as f64 * std::f64::consts::TAU;
    MOUTH_OPEN * (0.15 + 0.85 * t.sin().abs())
}

fn render(color: [u8; 3], mouth_angle: f64, pellets: bool) -> Vec<Icon> {
    SIZES
        .iter()
        .map(|&size| pacman_icon(size, color, mouth_angle, pellets))
        .collect()
}

/// Draw a Pac-Man facing right, anti-aliased by 4x4 supersampling.
///
/// `mouth_angle` is the mouth half-angle in radians (0 = closed mouth). An eye
/// is added from 22px up. When `pellets` is true and the icon is large enough,
/// small dots are drawn in front of the mouth.
///
/// Returns an ARGB32 (network byte order) icon.
fn pacman_icon(size: i32, color: [u8; 3], mouth_angle: f64, pellets: bool) -> Icon {
    const SS: i32 = 4;
    let mut data = vec![0u8; (size * size * 4) as usize];
    let center = (size as f64 - 1.0) / 2.0;
    let outline = (size as f64 * 0.06).clamp(0.6, 1.6);
    let radius = size as f64 / 2.0 - 0.5 - outline;
    let tan_mouth = mouth_angle.tan();
    let cos_mouth = mouth_angle.cos();
    let sin_mouth = mouth_angle.sin();
    let eye_center = (center + 0.14 * radius, center - 0.40 * radius);
    let eye_radius = 0.13 * radius;
    let with_eye = size >= 22;
    let total = (SS * SS) as u32;

    for y in 0..size {
        for x in 0..size {
            let mut covered = 0u32;
            let mut eye = 0u32;
            let mut border = 0u32;

            for sy in 0..SS {
                for sx in 0..SS {
                    let px = x as f64 + (sx as f64 + 0.5) / SS as f64;
                    let py = y as f64 + (sy as f64 + 0.5) / SS as f64;
                    let dx = px - center;
                    let dy = py - center;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let in_mouth = mouth_angle > 0.001 && dx > 0.0 && dy.abs() <= dx * tan_mouth;
                    let in_body = dist <= radius && !in_mouth;

                    if in_body {
                        covered += 1;
                        if with_eye {
                            let ex = px - eye_center.0;
                            let ey = py - eye_center.1;
                            if ex * ex + ey * ey <= eye_radius * eye_radius {
                                eye += 1;
                            }
                        }
                        continue;
                    }

                    let near_circle =
                        dist <= radius + outline && dist >= radius - outline;
                    let circle_border = near_circle
                        && !(mouth_angle > 0.001 && dx > 0.0 && dy.abs() <= dx * tan_mouth);
                    let mouth_border = mouth_angle > 0.001 && dx > 0.0 && dist <= radius + outline && {
                        let line_dist = (dy.abs() * cos_mouth - dx * sin_mouth).abs();
                        let along = dx * cos_mouth + dy.abs() * sin_mouth;
                        line_dist <= outline && along <= radius + outline
                    };
                    if circle_border || mouth_border {
                        border += 1;
                    }
                }
            }

            // Pellets in front of the mouth (updates state).
            let mut pellet = 0u32;
            if pellets && size >= 22 && mouth_angle > 0.001 {
                let pr = (size as f64 * 0.065).max(1.4);
                let defs = [
                    (center + radius * 0.58, center, pr),
                    (center + radius * 0.58 + pr * 2.8, center, pr * 0.75),
                ];
                for sy in 0..SS {
                    for sx in 0..SS {
                        let px = x as f64 + (sx as f64 + 0.5) / SS as f64;
                        let py = y as f64 + (sy as f64 + 0.5) / SS as f64;
                        let mut hit = false;
                        for (pcx, pcy, r) in defs {
                            let ddx = px - pcx;
                            let ddy = py - pcy;
                            if ddx * ddx + ddy * ddy <= r * r {
                                hit = true;
                                break;
                            }
                        }
                        if hit {
                            pellet += 1;
                        }
                    }
                }
            }

            let idx = ((y * size + x) * 4) as usize;
            if covered > 0 {
                let alpha = (covered * 255 / total) as u8;
                let rgb = if eye > 0 {
                    blend(color, EYE, eye as f64 / covered as f64)
                } else {
                    color
                };
                if border > 0 {
                    // Composite body over outline for a smooth edge.
                    let border_alpha = (border * 255 / total) as u8;
                    let [a, r, g, b] = over(
                        [alpha, rgb[0], rgb[1], rgb[2]],
                        [border_alpha, EYE[0], EYE[1], EYE[2]],
                    );
                    data[idx] = a;
                    data[idx + 1] = r;
                    data[idx + 2] = g;
                    data[idx + 3] = b;
                } else {
                    data[idx] = alpha;
                    data[idx + 1] = rgb[0];
                    data[idx + 2] = rgb[1];
                    data[idx + 3] = rgb[2];
                }
            } else if pellet > 0 {
                let alpha = (pellet * 255 / total) as u8;
                data[idx] = alpha;
                data[idx + 1] = color[0];
                data[idx + 2] = color[1];
                data[idx + 3] = color[2];
            } else if border > 0 {
                let alpha = (border * 255 / total) as u8;
                data[idx] = alpha;
                data[idx + 1] = EYE[0];
                data[idx + 2] = EYE[1];
                data[idx + 3] = EYE[2];
            }
        }
    }

    Icon { width: size, height: size, data }
}

fn blend(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    let mix = |i: usize| (a[i] as f64 * (1.0 - t) + b[i] as f64 * t).round() as u8;
    [mix(0), mix(1), mix(2)]
}

/// Composite ARGB `top` over ARGB `bottom`.
fn over(top: [u8; 4], bottom: [u8; 4]) -> [u8; 4] {
    let ta = top[0] as f64 / 255.0;
    let ba = bottom[0] as f64 / 255.0;
    let oa = ta + ba * (1.0 - ta);
    if oa <= 0.0 {
        return [0, 0, 0, 0];
    }
    let ch = |t: u8, b: u8| {
        (((t as f64 / 255.0) * ta + (b as f64 / 255.0) * ba * (1.0 - ta)) / oa * 255.0).round()
            as u8
    };
    [(oa * 255.0).round() as u8, ch(top[1], bottom[1]), ch(top[2], bottom[2]), ch(top[3], bottom[3])]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(icon: &Icon, x: i32, y: i32) -> [u8; 4] {
        let idx = ((y * icon.width + x) * 4) as usize;
        [icon.data[idx], icon.data[idx + 1], icon.data[idx + 2], icon.data[idx + 3]]
    }

    fn visible(icon: &Icon) -> impl Iterator<Item = (i32, i32, [u8; 4])> + '_ {
        (0..icon.height).flat_map(move |y| {
            (0..icon.width).filter_map(move |x| {
                let p = pixel(icon, x, y);
                (p[0] > 0).then_some((x, y, p))
            })
        })
    }

    #[test]
    fn updates_icon_has_open_mouth_eye_and_pellets() {
        let icon = pacman_icon(32, RED, MOUTH_OPEN, true);
        assert_eq!(icon.width, 32);
        assert_eq!(icon.height, 32);
        assert_eq!(icon.data.len(), 32 * 32 * 4);
        // left side is body
        assert_eq!(pixel(&icon, 4, 16), [255, RED[0], RED[1], RED[2]]);
        // wide mouth on the right is transparent (off the pellet row)
        assert_eq!(pixel(&icon, 28, 12)[0], 0);
        // corners are outside the circle
        assert_eq!(pixel(&icon, 0, 0)[0], 0);
        // the eye is darker than the body
        let eye = pixel(&icon, 18, 10);
        assert_eq!(eye[0], 255);
        assert!(eye[1] < RED[0]);
        // pellets in front of the mouth
        assert!(pixel(&icon, 24, 16)[0] > 0);
    }

    #[test]
    fn up_to_date_icon_has_small_mouth_and_is_distinct() {
        let open = pacman_icon(32, GREEN, MOUTH_OPEN, false);
        let idle = pacman_icon(32, GREEN, MOUTH_IDLE, false);
        // idle keeps a small mouth gap (Pac-Man identity), not a full circle
        assert_eq!(pixel(&idle, 27, 16)[0], 0);
        // ...but much less open than the updates icon.
        let open_gap = (0..32).filter(|&x| pixel(&open, x, 16)[0] == 0).count();
        let idle_gap = (0..32).filter(|&x| pixel(&idle, x, 16)[0] == 0).count();
        assert!(idle_gap > 0);
        assert!(idle_gap < open_gap);
        assert_ne!(open.data, idle.data);
    }

    #[test]
    fn tiny_icon_has_no_eye_and_no_pellets() {
        let icon = pacman_icon(16, RED, MOUTH_OPEN, true);
        // no pellets at 16px (they would clutter the tray)
        assert_eq!(pixel(&icon, 12, 7)[0], 0);
        // no eye blended into the body; visible pixels are body/outline/antialiased edge
        let eye_center = (8i32, 5i32);
        let p = pixel(&icon, eye_center.0, eye_center.1);
        assert_eq!(p, [255, RED[0], RED[1], RED[2]]);
        for (_, _, px) in visible(&icon) {
            // every visible pixel is on the red/outline ramp (no other hue)
            assert!(px[2] <= px[1] && px[3] <= px[2], "unexpected pixel {px:?}");
        }
    }

    #[test]
    fn notification_icon_is_materialized_as_png() {
        let path = notification_icon_path().expect("icon should be written");
        let bytes = std::fs::read(path).expect("icon file should exist");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn outline_contrasts_on_the_edge() {
        let icon = pacman_icon(32, GREEN, MOUTH_IDLE, false);
        // top edge: outline at the rim, body just inside
        let rim = pixel(&icon, 16, 0);
        assert!(rim[0] > 0);
        assert!(rim[1] < GREEN[0] || rim[2] < GREEN[1]);
        let body = pixel(&icon, 16, 4);
        assert_eq!(body, [255, GREEN[0], GREEN[1], GREEN[2]]);
    }

    #[test]
    fn red_and_green_differ() {
        let red = icons(true).to_vec();
        let green = icons(false).to_vec();
        assert_eq!(red.len(), green.len());
        assert_ne!(red[0].data, green[0].data);
    }

    #[test]
    fn chomp_cycles_within_the_open_mouth() {
        assert_eq!(chomp_angle(0), chomp_angle(ANIMATION_STEPS));
        assert!(chomp_angle(0) > 0.0);
        assert!(chomp_angle(2) <= MOUTH_OPEN + f64::EPSILON);
        let a = checking_icons(true, 0);
        let b = checking_icons(true, 2);
        let idx = a.iter().position(|i| i.width == 32).unwrap();
        assert_ne!(a[idx].data, b[idx].data);
    }
}
