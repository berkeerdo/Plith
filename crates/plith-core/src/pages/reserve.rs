//! The strip a pack draws along the island's bottom edge (`floor.reserve_bottom`): no text,
//! mark or control of a page may reach into it. A page that already clears the strip is left
//! alone; one that does not grows by the shortfall, so the strip takes the extra room.

use super::PageBuild;
use crate::draw::{LiveNode, Node};

/// The lowest y a node paints or answers to.
fn lowest(node: &Node) -> Option<f64> {
    match node {
        Node::Text { rect, .. } | Node::Image { rect, .. } | Node::Fill { rect, .. } => {
            Some(rect.y + rect.h)
        }
        Node::Station { y, .. } => Some(*y),
        Node::Stroke { points, .. } | Node::Polygon { points, .. } => {
            points.iter().map(|p| p.1).reduce(f64::max)
        }
        Node::Inset { list, y, scale, .. } => Some(y + list.size.1 * scale),
        Node::Live(
            LiveNode::Meter { rect, .. }
            | LiveNode::Trace { rect, .. }
            | LiveNode::Seek { rect, .. }
            | LiveNode::Elapsed { rect, .. }
            | LiveNode::Scroll { rect, .. },
        ) => Some(rect.y + rect.h),
    }
}

/// The lowest point any node or hit target of `build` reaches.
pub(crate) fn content_bottom(build: &PageBuild) -> f64 {
    let nodes = build.list.nodes.iter().filter_map(lowest);
    let targets = build.targets.iter().map(|t| t.rect.y + t.rect.h);
    nodes.chain(targets).fold(0.0, f64::max)
}

/// `build` with its height raised until everything it draws sits at or above
/// `height - reserve`. With a reserve of 0 or less, or a page that already clears it, the page
/// is returned unchanged.
#[must_use]
pub fn clear(mut build: PageBuild, reserve: f64) -> PageBuild {
    if reserve <= 0.0 {
        return build;
    }
    let needed = content_bottom(&build) + reserve;
    if needed > build.list.size.1 {
        build.list.size.1 = needed;
        build.shape.height = needed;
    }
    build
}

#[cfg(test)]
mod tests;
