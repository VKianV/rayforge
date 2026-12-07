use crate::{
    geometries::{HitRecord, Hittable},
    interval::Interval,
    material::Material,
    ray::Ray,
    vec3::Point3,
};

pub struct Triangle {
    pub a: Point3,
    pub b: Point3,
    pub c: Point3,
    pub material: Material,
}

impl Triangle {
    #[must_use]
    pub fn new(a: Point3, b: Point3, c: Point3, material: impl Into<Material>) -> Self {
        Self {
            a,
            b,
            c,
            material: material.into(),
        }
    }
}

impl Hittable for Triangle {
    fn hit<'a>(
        &self,
        ray: &Ray,
        ray_distance_interval: Interval,
        hit_record: &'a mut HitRecord,
    ) -> Option<&'a mut HitRecord> {
        const EPSILON: f32 = 1e-8;

        let edge1 = self.b - self.a;
        let edge2 = self.c - self.a;

        // --- Möller–Trumbore ---
        let ray_cross_e2 = ray.direction().cross(edge2);
        let det = edge1.dot(ray_cross_e2);

        // Ray parallel to the triangle's plane.
        if det.abs() < EPSILON {
            return None;
        }

        let inv_det = 1.0 / det;
        let s = ray.origin() - self.a;
        let u = inv_det * s.dot(ray_cross_e2);
        if u < 0.0 || u > 1.0 {
            return None;
        }

        let s_cross_e1 = s.cross(edge1);
        let v = inv_det * ray.direction().dot(s_cross_e1);
        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        let t = inv_det * edge2.dot(s_cross_e1);

        // Respect the caller's interval (this is what kills shadow acne).
        if !ray_distance_interval.surrounds(t) {
            return None;
        }

        let outward_normal = edge1.cross(edge2).unit();

        hit_record.point = ray.at(t);
        hit_record.distance = t;
        hit_record.material = Some(self.material); // Material is Copy
        hit_record.set_face_and_normal(ray, outward_normal);

        Some(hit_record)
    }
}
