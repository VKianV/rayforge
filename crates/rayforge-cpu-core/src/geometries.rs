use crate::{
    geometries::{cylinder::Cylinder, sphere::Sphere, triangle::Triangle},
    interval::Interval,
    material::Material,
    ray::Ray,
    vec3::{Point3, Vec3},
};

pub mod cylinder;
pub mod hittable_list;
pub mod sphere;
pub mod triangle;

pub trait Hittable: Send + Sync {
    fn hit<'a>(
        &self,
        ray: &Ray,
        ray_distance_interval: Interval,
        hit_record: &'a mut HitRecord,
    ) -> Option<&'a mut HitRecord>;
}

#[derive(Default)]
pub struct HitRecord {
    pub point: Point3,
    pub normal: Vec3,
    pub material: Option<Material>,
    pub distance: f32,
    pub front_face: bool,
}

impl HitRecord {
    /// NOTE: `outward_normal` is assumed to have unit length.
    pub fn set_face_and_normal(&mut self, ray: &Ray, outward_normal: Vec3) {
        self.front_face = ray.direction().dot(outward_normal) < 0.0;
        self.normal = if self.front_face {
            outward_normal
        } else {
            -outward_normal
        };
    }
}

pub enum Geometries {
    Sphere(Sphere),
    Triangle(Triangle),
    Cylinder(Cylinder),
}

impl Hittable for Geometries {
    fn hit<'a>(
        &self,
        ray: &Ray,
        ray_distance_interval: Interval,
        hit_record: &'a mut HitRecord,
    ) -> Option<&'a mut HitRecord> {
        match self {
            Self::Sphere(sphere) => sphere.hit(ray, ray_distance_interval, hit_record),
            Self::Triangle(t) => t.hit(ray, ray_distance_interval, hit_record),
            Self::Cylinder(c) => c.hit(ray, ray_distance_interval, hit_record),
        }
    }
}

impl From<Sphere> for Geometries {
    fn from(s: Sphere) -> Self {
        Self::Sphere(s)
    }
}

impl From<Triangle> for Geometries {
    // ← add
    fn from(t: Triangle) -> Self {
        Self::Triangle(t)
    }
}

impl From<Cylinder> for Geometries {
    // ← add
    fn from(c: Cylinder) -> Self {
        Self::Cylinder(c)
    }
}
