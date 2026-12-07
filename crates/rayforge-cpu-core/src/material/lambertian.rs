use crate::{
    color::RGB,
    geometries::HitRecord,
    material::{ScatterRecord, Scatterable},
    ray::Ray,
    vec3::Vec3,
};
use rander::Rng;

#[derive(Clone, Copy)]
pub struct Lambertian {
    pub albedo: RGB,
}

impl Lambertian {
    #[must_use]
    pub const fn new(albedo: RGB) -> Self {
        Self { albedo }
    }
}

impl Scatterable for Lambertian {
    fn scatter<'a>(
        &self,
        _ray_in: &Ray,
        hit_record: &HitRecord,
        rng: &mut Rng,
        scatter_record: &'a mut ScatterRecord,
    ) -> Option<&'a mut ScatterRecord> {
        let mut scatter_direction = hit_record.normal + Vec3::random_unit_vector(rng);

        if scatter_direction.near_zero() {
            scatter_direction = hit_record.normal;
        }

        scatter_record.attenuation = self.albedo;
        scatter_record.scattered = Ray::new(hit_record.point, scatter_direction);

        Some(scatter_record)
    }
}
