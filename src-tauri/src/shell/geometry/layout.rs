#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) struct Rect(pub i32, pub i32, pub i32, pub i32);

impl Rect {
    pub fn fit(self, Self(x, y, w, h): Self) -> Self {
        let width = self.2.clamp(1, w);
        let height = self.3.clamp(1, h);
        Self(
            self.0.clamp(x, x + w - width),
            self.1.clamp(y, y + h - height),
            width,
            height,
        )
    }
    fn overlaps(self, b: Self) -> bool {
        self.0 < b.0 + b.2 && b.0 < self.0 + self.2 && self.1 < b.1 + b.3 && b.1 < self.1 + self.3
    }
    pub fn avoid(self, area: Self, b: Self) -> (Self, Option<Self>) {
        if !self.overlaps(b) {
            return (self, None);
        }
        for gap in [12, 0] {
            for (x, y) in [
                (b.0 + b.2 + gap, b.1),
                (b.0 - self.2 - gap, b.1),
                (b.0, b.1 - self.3 - gap),
                (b.0, b.1 + b.3 + gap),
            ] {
                let next = Self(x, y, self.2, self.3).fit(area);
                if !next.overlaps(b) {
                    return (next, None);
                }
            }
        }
        // A centered window may have no room on either side. Tile as a last resort.
        if area.2 >= area.3 {
            let width = b.2.min(area.2 / 2);
            let left = Self(area.0, b.1, width, b.3).fit(area);
            let right = Self(area.0 + width, self.1, self.2.min(area.2 - width), self.3).fit(area);
            (right, Some(left))
        } else {
            let height = b.3.min(area.3 / 2);
            let top = Self(b.0, area.1, b.2, height).fit(area);
            let bottom =
                Self(self.0, area.1 + height, self.2, self.3.min(area.3 - height)).fit(area);
            (bottom, Some(top))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_monitor() {
        let area = Rect(-1920, -100, 1920, 1080);
        let b = Rect(-1200, 100, 480, 780);
        let (a, change) = b.avoid(area, b);
        assert!(change.is_none() && !a.overlaps(b));
        assert_eq!(a.fit(area), a);
    }
    #[test]
    fn disconnected_monitor() {
        assert_eq!(
            Rect(-1800, 1200, 1500, 800).fit(Rect(0, 0, 1280, 720)),
            Rect(0, 0, 1280, 720)
        );
    }
    #[test]
    fn tile_small_displays() {
        for area in [Rect(0, 0, 1024, 720), Rect(0, 0, 720, 1024)] {
            let b = Rect(200, 100, 580, 700).fit(area);
            let (a, change) = b.avoid(area, b);
            let other = change.unwrap_or(b);
            assert!(!a.overlaps(other));
            assert_eq!(a.fit(area), a);
            assert_eq!(other.fit(area), other);
        }
    }
}
