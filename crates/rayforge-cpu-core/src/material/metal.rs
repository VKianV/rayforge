use crate::{
    color::RGB,
    geometries::HitRecord,
    material::{ScatterRecord, Scatterable},
    ray::Ray,
    vec3::Vec3,
};
use rander::Rng;

#[derive(Clone, Copy)]
pub struct Metal {
    pub albedo: RGB,
    fuzz: f32,
}

impl Metal {
    #[must_use]
    pub const fn new(albedo: RGB, fuzz: f32) -> Self {
        Self {
            albedo,
            fuzz: fuzz.min(1.0),
        }
    }
}

impl Scatterable for Metal {
    fn scatter<'a>(
        &self,
        ray_in: &Ray,
        hit_record: &HitRecord,
        rng: &mut Rng,
        scatter_record: &'a mut ScatterRecord,
    ) -> Option<&'a mut ScatterRecord> {
        let reflected_direction = ray_in.direction().unit().reflect(hit_record.normal)
            + self.fuzz * Vec3::random_unit_vector(rng);

        if reflected_direction.dot(hit_record.normal) <= 0.0 {
            return None; // absorbed
        }

        scatter_record.attenuation = self.albedo;
        scatter_record.scattered = Ray::new(hit_record.point, reflected_direction);

        Some(scatter_record)
    }
}
