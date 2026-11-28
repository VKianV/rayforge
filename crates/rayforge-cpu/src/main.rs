use rayforge_cpu_core::{
    app_error::AppError,
    camera::CameraBuilder,
    color::RGB,
    geometries::{hittable_list::HittableList, sphere::Sphere},
    material::{dielectric::Dielectric, lambertian::Lambertian, metal::Metal},
    vec3::Point3,
};
use std::process;

fn main() -> ! {
    match run() {
        Ok(_) => process::exit(0),
        Err(e) => {
            eprintln!("{e}");
            process::exit(1);
        }
    }
}

fn run() -> Result<(), AppError> {
    CameraBuilder::from_config("config.env").build()?.render(
        &HittableList::default()
            .add(Sphere::new(
                Point3::new(0.0, -100.5, -1.0),
                100.0,
                Lambertian::new(RGB::new(0.8, 0.8, 0.0)),
            ))
            .add(Sphere::new(
                Point3::new(0.0, 0.0, -1.2),
                0.5,
                Lambertian::new(RGB::new(0.1, 0.2, 0.5)),
            ))
            .add(Sphere::new(
                Point3::new(-1.0, 0.0, -1.0),
                0.5,
                Dielectric::new(1.50),
            ))
            .add(Sphere::new(
                Point3::new(-1.0, 0.0, -1.0),
                0.4,
                Dielectric::new(1.00 / 1.50),
            ))
            .add(Sphere::new(
                Point3::new(1.0, 0.0, -1.0),
                0.5,
                Metal::new(RGB::new(0.8, 0.6, 0.2), 0.0),
            )),
    )?;

    Ok(())
}
