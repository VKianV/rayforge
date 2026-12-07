use crate::{
    color::RGB,
    geometries::HitRecord,
    material::{ScatterRecord, Scatterable},
    ray::Ray,
};
use rander::Rng;

#[derive(Clone, Copy)]
pub struct Dielectric {
    refraction_index: f32,
}

impl Dielectric {
    #[must_use]
    pub const fn new(refraction_index: f32) -> Self {
        Self { refraction_index }
    }

    fn reflectance(cosine: f32, refraction_index: f32) -> f32 {
        let mut r0 = (1.0 - refraction_index) / (1.0 + refraction_index);
        r0 *= r0;
        r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
    }
}

impl Scatterable for Dielectric {
    fn scatter<'a>(
        &self,
        ray_in: &Ray,
        hit_record: &HitRecord,
        rng: &mut Rng,
        scatter_record: &'a mut ScatterRecord,
    ) -> Option<&'a mut ScatterRecord> {
        let refraction_index = if hit_record.front_face {
            1.0 / self.refraction_index
        } else {
            self.refraction_index
        };

        let unit_diriction = ray_in.direction().unit();
        let cos_theta = (-unit_diriction).dot(hit_record.normal).min(1.0);
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let cannot_refract = refraction_index * sin_theta > 1.0;
        let direction =
            if cannot_refract || Self::reflectance(cos_theta, refraction_index) > rng.next_f32() {
                unit_diriction.reflect(hit_record.normal)
            } else {
                unit_diriction.refract(hit_record.normal, refraction_index)
            };

        scatter_record.attenuation = RGB::ONE;
        scatter_record.scattered = Ray::new(hit_record.point, direction);

        Some(scatter_record)
    }
}
