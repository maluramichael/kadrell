//! Drawn parts of the tree rows: the type symbol of a session in its status color (Claude, Codex, Pi, terminal, server),
//! the status shapes for "differentiate without color" and the favorite heart.
//! Alle Maße kommen in Punkten schon mit der UI-Größe multipliziert.

use gpui::{BorderStyle, Bounds, Hsla, IntoElement, Pixels, Styled, canvas, fill, point, px, quad, size};

use kadrell_core::AgentKind;

use super::groups::tool_icons;
use super::tree_rules::{self, DotShape, RING_INSET, RING_WIDTH};

fn rect_at(b: Bounds<Pixels>, (x, y, w, h): tree_rules::Frac) -> Bounds<Pixels> {
    let (bw, bh) = (b.size.width, b.size.height);
    Bounds::new(point(b.origin.x + bw * x, b.origin.y + bh * y), size(bw * w, bh * h))
}

fn disc(window: &mut gpui::Window, b: Bounds<Pixels>, color: Hsla) {
    window.paint_quad(fill(b, color).corner_radii(b.size.width / 2.));
}

fn ring(window: &mut gpui::Window, b: Bounds<Pixels>, color: Hsla, scale: f32) {
    let inset = px(RING_INSET * scale);
    let inner = Bounds::new(point(b.origin.x + inset, b.origin.y + inset), size(b.size.width - inset * 2., b.size.height - inset * 2.));
    window.paint_quad(quad(inner, inner.size.width / 2., gpui::transparent_black(), px(RING_WIDTH * scale), color, BorderStyle::Solid));
}

fn paint_marks(window: &mut gpui::Window, b: Bounds<Pixels>, shape: DotShape, mark: Hsla) {
    for (n, frac) in tree_rules::marks(shape).into_iter().enumerate() {
        let r = rect_at(b, frac);
        // Beim Ausrufezeichen ist der zweite Teil der Punkt unter dem Strich.
        let round = shape == DotShape::Bang && n == 1;
        window.paint_quad(fill(r, mark).corner_radii(if round { r.size.width / 2. } else { px(0.) }));
    }
}

/// Statuspunkt der Größe `diameter` (mit UI-Größe `scale`): Scheibe, bei `Ring` nur ein Ring, bei `Pause`/`Bang` mit
/// einem Zeichen in `mark` darauf.
pub fn status_dot(shape: DotShape, color: Hsla, mark: Hsla, diameter: f32, scale: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, (), window, _| match shape {
            DotShape::Ring => ring(window, b, color, scale),
            _ => {
                disc(window, b, color);
                paint_marks(window, b, shape, mark);
            }
        },
    )
    .size(px(diameter))
    .flex_none()
}

/// Gefülltes Herz der Größe `size` (Favorit in der Kopfzeile, 12 x 12) in Gruppenfarbe.
pub fn heart_filled(color: Hsla, size: f32) -> impl IntoElement {
    tool_icons::heart_at(size, color, true)
}

/// What runs in a session. Its symbol, in the status color, is the status indicator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TypeIcon {
    Server,
    Computer,
    Claude,
    Pi,
    Codex,
}

/// Remote before terminal before agent: what runs behind ssh is unknown.
pub fn type_icon(remote: bool, shell: bool, agent: AgentKind) -> TypeIcon {
    if remote {
        TypeIcon::Server
    } else if shell {
        TypeIcon::Computer
    } else {
        match agent {
            AgentKind::Pi => TypeIcon::Pi,
            AgentKind::Codex => TypeIcon::Codex,
            AgentKind::Claude => TypeIcon::Claude,
        }
    }
}

/// The type symbol in an area of `size` x `size`.
pub fn type_icon_element(kind: TypeIcon, color: Hsla, size: f32) -> gpui::AnyElement {
    match kind {
        TypeIcon::Server => tool_icons::server_at(size, color).into_any_element(),
        TypeIcon::Computer => tool_icons::computer_at(size, color).into_any_element(),
        TypeIcon::Claude => tool_icons::claude_at(size, color).into_any_element(),
        TypeIcon::Pi => tool_icons::pi_at(size, color).into_any_element(),
        TypeIcon::Codex => tool_icons::codex_at(size, color).into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_icon_order_is_remote_shell_agent() {
        assert_eq!(type_icon(true, true, AgentKind::Pi), TypeIcon::Server);
        assert_eq!(type_icon(false, true, AgentKind::Pi), TypeIcon::Computer);
        assert_eq!(type_icon(false, false, AgentKind::Pi), TypeIcon::Pi);
        assert_eq!(type_icon(false, false, AgentKind::Codex), TypeIcon::Codex);
        assert_eq!(type_icon(false, false, AgentKind::Claude), TypeIcon::Claude);
    }
}
