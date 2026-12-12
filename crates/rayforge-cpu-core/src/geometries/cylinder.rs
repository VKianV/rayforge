use crate::{
    geometries::{HitRecord, Hittable},
    interval::Interval,
    material::Material,
    ray::Ray,
    vec3::{Point3, Vec3},
};

pub struct Cylinder {
    pub center: Point3,
    pub axis: Vec3, // unit
    pub radius: f32,
    pub half_height: f32, // f32::INFINITY → infinite tube
    pub material: Material,
}

impl Cylinder {
    #[must_use]
    pub fn new(
        center: Point3,
        axis: Vec3,
        radius: f32,
        half_height: f32,
        material: impl Into<Material>,
    ) -> Self {
        Self {
            center,
            axis: axis.unit(),
            radius: radius.max(0.0),
            half_height: half_height.max(0.0),
            material: material.into(),
        }
    }
}

impl Hittable for Cylinder {
    fn hit<'a>(
        &self,
        ray: &Ray,
        ray_distance_interval: Interval,
        hit_record: &'a mut HitRecord,
    ) -> Option<&'a mut HitRecord> {
        const EPS: f32 = 1e-8;

        let oc = ray.origin() - self.center;
        let d = ray.direction();

        let d_par = self.axis * d.dot(self.axis);
        let oc_par = self.axis * oc.dot(self.axis);
        let d_perp = d - d_par;
        let oc_perp = oc - oc_par;

        let a = d_perp.dot(d_perp);
        let b = 2.0 * oc_perp.dot(d_perp);
        let c = oc_perp.dot(oc_perp) - self.radius * self.radius;

        let mut best_t = f32::INFINITY;
        let mut best_n = Vec3::ZERO;

        // ---------- side wall ----------
        if a > EPS {
            let disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                let sqrt_disc = disc.sqrt();
                let inv_2a = 0.5 / a;
                // near root first; if it's outside the axial extent, try far root
                for t in [(-b - sqrt_disc) * inv_2a, (-b + sqrt_disc) * inv_2a] {
                    if !ray_distance_interval.surrounds(t) || t >= best_t {
                        continue;
                    }
                    let p = ray.at(t);
                    let h = (p - self.center).dot(self.axis);
                    if h.abs() <= self.half_height + EPS {
                        // radial outward normal — already length r before /r
                        best_t = t;
                        best_n = (p - self.center - self.axis * h) / self.radius;
                        break;
                    }
                }
            }
        }

        // ---------- caps (skip for infinite tube) ----------
        let d_axis = d.dot(self.axis);
        if self.half_height.is_finite() && d_axis.abs() > EPS {
            for sign in [1.0_f32, -1.0] {
                let cap_center = self.center + self.axis * (sign * self.half_height);
                let t = (cap_center - ray.origin()).dot(self.axis) / d_axis;
                if !ray_distance_interval.surrounds(t) || t >= best_t {
                    continue;
                }
                let p = ray.at(t);
                if (p - cap_center).length_squared() <= self.radius * self.radius + EPS {
                    best_t = t;
                    best_n = self.axis * sign;
                }
            }
        }

        if best_t.is_finite() {
            hit_record.point = ray.at(best_t);
            hit_record.distance = best_t;
            hit_record.material = Some(self.material); // Material is Copy
            hit_record.set_face_and_normal(ray, best_n);

            Some(hit_record)
        } else {
            None
        }
    }
}
