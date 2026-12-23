use crate::vec3::Vec3;

/// something solid seen from above, nothing goes through it
#[derive(Clone, Copy)]
pub struct Wall {
    low: (f32, f32),
    high: (f32, f32),
}

impl Wall {
    /// a rectangle around a point, with its size along x and along z
    pub fn new(center: Vec3, size_x: f32, size_z: f32) -> Wall {
        Wall {
            low: (center.x - size_x / 2.0, center.z - size_z / 2.0),
            high: (center.x + size_x / 2.0, center.z + size_z / 2.0),
        }
    }

    pub fn has(&self, x: f32, z: f32) -> bool {
        (self.low.0..=self.high.0).contains(&x) && (self.low.1..=self.high.1).contains(&z)
    }

    pub fn center(&self) -> (f32, f32) {
        (
            (self.low.0 + self.high.0) / 2.0,
            (self.low.1 + self.high.1) / 2.0,
        )
    }

    pub fn moved(&self, by: Vec3) -> Wall {
        Wall {
            low: (self.low.0 + by.x, self.low.1 + by.z),
            high: (self.high.0 + by.x, self.high.1 + by.z),
        }
    }

    /// push a circle out of the wall, if it touches it
    pub fn stay_out(&self, x: &mut f32, z: &mut f32, radius: f32) -> bool {
        let near_x = x.clamp(self.low.0, self.high.0);
        let near_z = z.clamp(self.low.1, self.high.1);
        let (dx, dz) = (*x - near_x, *z - near_z);
        let gap = dx.hypot(dz);
        if gap >= radius {
            return false;
        }
        if gap > 1e-4 {
            *x = near_x + dx / gap * radius;
            *z = near_z + dz / gap * radius;
            return true;
        }
        // already inside, leave through the closest side
        let ways = [
            (*x - self.low.0, -1.0, 0.0),
            (self.high.0 - *x, 1.0, 0.0),
            (*z - self.low.1, 0.0, -1.0),
            (self.high.1 - *z, 0.0, 1.0),
        ];
        let out = ways.iter().min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(&(depth, dx, dz)) = out {
            *x += dx * (depth + radius);
            *z += dz * (depth + radius);
        }
        true
    }
}

/// push a circle out of a list of walls, true if it touched any
pub fn stay_out(walls: &[Wall], x: &mut f32, z: &mut f32, radius: f32) -> bool {
    let mut touched = false;
    for wall in walls {
        touched |= wall.stay_out(x, z, radius);
    }
    touched
}

/// a wall in any direction, made of small squares in a row
pub fn row(from: Vec3, to: Vec3, thick: f32) -> impl Iterator<Item = Wall> {
    let count = ((to - from).length() / thick).ceil().max(1.0);
    (0..=count as i32).map(move |i| Wall::new(from.lerp(to, i as f32 / count), thick, thick))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vec3::vec3;

    #[test]
    fn walls_push_out() {
        let wall = Wall::new(vec3(1.0, 0.0, 0.5), 2.0, 1.0);
        for (x, z) in [(-0.1, 0.5), (0.1, 0.5), (1.9, 0.9), (2.2, 1.2)] {
            let (mut px, mut pz) = (x, z);
            assert!(wall.stay_out(&mut px, &mut pz, 0.35));
            assert!(!wall.stay_out(&mut px, &mut pz, 0.3499));
        }
        assert!(!wall.stay_out(&mut 5.0, &mut 5.0, 0.35));
    }

    #[test]
    fn a_row_has_no_holes() {
        let walls: Vec<Wall> = row(vec3(0.0, 0.0, 0.0), vec3(3.0, 0.0, 2.0), 0.2).collect();
        for i in 0..=100 {
            let t = i as f32 / 100.0;
            assert!(stay_out(&walls, &mut (3.0 * t), &mut (2.0 * t), 0.1));
        }
    }
}
