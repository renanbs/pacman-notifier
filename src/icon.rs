use std::sync::LazyLock;

use ksni::Icon;

pub const RED: [u8; 3] = [0xd3, 0x2f, 0x2f];
pub const GREEN: [u8; 3] = [0x2f, 0xa4, 0x4f];
const EYE: [u8; 3] = [0x1b, 0x1b, 0x1b];
/// Mouth half-angle when fully open: 30°.
const MOUTH_OPEN: f64 = std::f64::consts::PI / 6.0;
const ANIMATION_STEPS: u8 = 8;

const SIZES: [i32; 5] = [16, 22, 24, 32, 48];

/// Pac-Man icons: red when updates are pending, green when up to date.
/// Open mouth = updates; closed mouth = up to date, so state is readable
/// without relying on color alone.
pub fn icons(has_updates: bool) -> &'static [Icon] {
    static RED_ICONS: LazyLock<Vec<Icon>> = LazyLock::new(|| render(RED, MOUTH_OPEN));
    static GREEN_ICONS: LazyLock<Vec<Icon>> = LazyLock::new(|| render(GREEN, 0.0));
    if has_updates {
        &RED_ICONS[..]
    } else {
        &GREEN_ICONS[..]
    }
}

/// One chomping frame, shown while a check is running.
pub fn checking_icons(has_updates: bool, phase: u8) -> Vec<Icon> {
    let color = if has_updates { RED } else { GREEN };
    render(color, chomp_angle(phase))
}

fn chomp_angle(phase: u8) -> f64 {
    let t = (phase % ANIMATION_STEPS) as f64 / ANIMATION_STEPS as f64 * std::f64::consts::TAU;
    MOUTH_OPEN * (0.15 + 0.85 * t.sin().abs())
}

fn render(color: [u8; 3], mouth_angle: f64) -> Vec<Icon> {
    SIZES
        .iter()
        .map(|&size| pacman_icon(size, color, mouth_angle))
        .collect()
}

/// Draw a Pac-Man facing right, anti-aliased by 4x4 supersampling.
///
/// `mouth_angle` is the mouth half-angle in radians (0 = closed mouth). An eye
/// is added from 22px up; below that it would be a blur.
///
/// Returns an ARGB32 (network byte order) icon.
fn pacman_icon(size: i32, color: [u8; 3], mouth_angle: f64) -> Icon {
    const SS: i32 = 4;
    let mut data = vec![0u8; (size * size * 4) as usize];
    let center = (size as f64 - 1.0) / 2.0;
    let radius = size as f64 / 2.0 - 1.0;
    let tan_mouth = mouth_angle.tan();
    let eye_center = (center + 0.14 * radius, center - 0.40 * radius);
    let eye_radius = 0.13 * radius;
    let with_eye = size >= 22;

    for y in 0..size {
        for x in 0..size {
            let mut covered = 0u32;
            let mut eye = 0u32;
            for sy in 0..SS {
                for sx in 0..SS {
                    let px = x as f64 + (sx as f64 + 0.5) / SS as f64;
                    let py = y as f64 + (sy as f64 + 0.5) / SS as f64;
                    let dx = px - center;
                    let dy = py - center;
                    let inside_circle = dx * dx + dy * dy <= radius * radius;
                    let inside_mouth = dx > 0.0 && dy.abs() <= dx * tan_mouth;
                    if inside_circle && !inside_mouth {
                        covered += 1;
                        if with_eye {
                            let ex = px - eye_center.0;
                            let ey = py - eye_center.1;
                            if ex * ex + ey * ey <= eye_radius * eye_radius {
                                eye += 1;
                            }
                        }
                    }
                }
            }
            let alpha = (covered * 255 / (SS * SS) as u32) as u8;
            let rgb = if eye > 0 {
                blend(color, EYE, eye as f64 / covered as f64)
            } else {
                color
            };
            let idx = ((y * size + x) * 4) as usize;
            data[idx] = alpha;
            data[idx + 1] = rgb[0];
            data[idx + 2] = rgb[1];
            data[idx + 3] = rgb[2];
        }
    }

    Icon { width: size, height: size, data }
}

fn blend(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    let mix = |i: usize| (a[i] as f64 * (1.0 - t) + b[i] as f64 * t).round() as u8;
    [mix(0), mix(1), mix(2)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(icon: &Icon, x: i32, y: i32) -> [u8; 4] {
        let idx = ((y * icon.width + x) * 4) as usize;
        [icon.data[idx], icon.data[idx + 1], icon.data[idx + 2], icon.data[idx + 3]]
    }

    #[test]
    fn updates_icon_has_open_mouth_and_eye() {
        let icon = pacman_icon(32, RED, MOUTH_OPEN);
        assert_eq!(icon.width, 32);
        assert_eq!(icon.height, 32);
        assert_eq!(icon.data.len(), 32 * 32 * 4);
        // left side is body, fully opaque, ARGB order
        assert_eq!(pixel(&icon, 4, 16), [255, RED[0], RED[1], RED[2]]);
        // mouth on the right is transparent
        assert_eq!(pixel(&icon, 28, 16)[0], 0);
        // corners are outside the circle
        assert_eq!(pixel(&icon, 0, 0)[0], 0);
        // the eye is darker than the body
        let eye = pixel(&icon, 18, 10);
        assert_eq!(eye[0], 255);
        assert!(eye[1] < RED[0]);
    }

    #[test]
    fn up_to_date_icon_has_closed_mouth() {
        let icon = pacman_icon(32, GREEN, 0.0);
        // no mouth gap: the right side is solid body
        assert_eq!(pixel(&icon, 28, 16), [255, GREEN[0], GREEN[1], GREEN[2]]);
    }

    #[test]
    fn tiny_icon_skips_the_eye() {
        let icon = pacman_icon(16, RED, MOUTH_OPEN);
        // every visible pixel keeps the body color: no eye was blended in
        for px in icon.data.chunks_exact(4) {
            if px[0] > 0 {
                assert_eq!(&px[1..], &RED);
            }
        }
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
