use std::path::PathBuf;
use html_builder::{Document, Translation, a, colspan, href, li, p, rowspan, table, th, thead, tr, ul};
use parry3d_f64::{math::Vec3, shape::TriMesh};

fn init_document(
    style_path: &PathBuf,
) -> Document {
    let translation = vec![
        ("Отчёт по элементам помещений", "Room elements report"),
        ("Гидростатические данные", r#"Hydrostatic data"#),
        ("Обозначения:", "Nomenclature:"),
        (", Осадка на миделе, [м]", ", Draught at amidships, [m]"), 
        (", Объемное водоизмещение,", ", Volume Displacement,"),
        (", Абсцисса центра величины, [м]", ", Longitudinal Center of Buoyancy, [m]"),
        (", Ордината центра величины, [м]", ", Transverse Center of Buoyancy, [m]"),
        (", Аппликата центра величины, [м]", ", Vertical Center of Buoyancy, [m]"),
        (", Площадь ватерлинии,", ", Waterplane Area,"),
        (", Абсцисса центра тяжести площади ватерлинии, [м]", ", Longitudinal Center of Floatation, [m]"),
        (", Ордината центра тяжести площади ватерлинии, [м]", ", Transverse Center of Floatation, [m]"),
        (", Аппликата центра тяжести площади ватерлинии, [м]", ", Vertical Center of Floatation, [m]"),
        (", Поперечный момент инерции площади ватерлинии,", ", Transverse Moment of Inertia of Waterplane Area,"),
        (", Продольный момент инерции площади ватерлинии,", ", Longitudinal Moment of Inertia of Waterplane Area,"),
        (", Поперечный метацентрический радиус, [м]", ", Transverse Metacentric Radius, [m]"),
        (", Продольный метацентрический радиус, [м]", ", Longitudinal Metacentric Radius, [m]"),
        (", Аппликата поперечного метацентра, [м]", ", Transverse Metacenter Height Above the Baseplane, [m]"),
        (", Аппликата продольного метацентра, [м]", ", Longitudinal Metacenter Height Above the Baseplane, [m]"),
        ("Крен [град]", "Roll [degree]"),
        ("Дифферент [град]", "Trim [degree]"),
        ("Координаты центра объёма", "Coordinates of the center of buoyancy"),
        ("Элементы ватерлинии", "Waterline elements"),
        ("Метацентр", "Metacentric data"),
        ("Координаты центра площади", "Coordinates of center of floatation"),
        ("Момент инерции", "Moment of Inertia"),
        ("Т [м]", "Т [m]"), 
        (" [м³]", " [m³]"),
        (" [м]", " [m]"),
        (" [м²]", " [m²]"),
        (" [м⁴]", " [m⁴]"),
    ].into_iter()
    .map(|(key, val)| (key.to_string(), val.to_string()));
    Document::new()
    .localize(Translation::new(translation))
    .title(r#"Отчет "Гидростатические данные""#)
    .style(std::fs::read_to_string(style_path).expect("Error to read `style.css` file"))
    .header(|header| header
        .class("main-header")
        .h1(|el| el
            .class("main-title")
            .text("Гидростатические данные")
        )
        .el(p(), |el| el.text("Обозначения:"))
        .el(ul(), |ul| ul
            .el(li(), |li| li.raw("<i>T</i>").text(", Осадка на миделе, [м]"))
            .el(li(), |li| li.raw("<i>V</i>").text(", Объемное водоизмещение,").text(" [м³]"))
            .el(li(), |li| li.raw("<i>X</i><sub>C</sub>").text(", Абсцисса центра величины, [м]"))
            .el(li(), |li| li.raw("<i>Y</i><sub>C</sub>").text(", Ордината центра величины, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>C</sub>").text(", Аппликата центра величины, [м]"))
            .el(li(), |li| li.raw("<i>S</i>").text(", Площадь ватерлинии,").text(" [м²]"))
            .el(li(), |li| li.raw("<i>X</i><sub>f</sub>").text(", Абсцисса центра тяжести площади ватерлинии, [м]"))
            .el(li(), |li| li.raw("<i>Y</i><sub>f</sub>").text(", Ордината центра тяжести площади ватерлинии, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>f</sub>").text(", Аппликата центра тяжести площади ватерлинии, [м]"))
            .el(li(), |li| li.raw("<i>IS</i><sub>XX</sub>").text(", Поперечный момент инерции площади ватерлинии,").text(" [м⁴]"))
            .el(li(), |li| li.raw("<i>IS</i><sub>YY</sub>").text(", Продольный момент инерции площади ватерлинии,").text(" [м⁴]"))
            .el(li(), |li| li.raw("<i>r</i>").text(", Поперечный метацентрический радиус, [м]"))
            .el(li(), |li| li.raw("<i>R</i>").text(", Продольный метацентрический радиус, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>m</sub>").text(", Аппликата поперечного метацентра, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>M</sub>").text(", Аппликата продольного метацентра, [м]"))
        )
    )
}
fn calculate_table(
    mesh: &TriMesh,
    heel: f64,
    trim: f64,
    draught_steps: &Vec<f64>
) -> Vec<(f64, f64, Vec3, f64, Vec3, f64, f64, f64, f64, f64, f64)> {
    let mut result = Vec::with_capacity(draught_steps.len() + 1);
    let aabb = mesh.local_aabb();
    let min_z = aabb.mins.z;
    for draught in draught_steps {
        let (vol, vol_center) = sal_3dlib::calculate_hydrostatic(&mesh, Vec3 { x: 73.805, y: 0.0, z: min_z }, heel, trim, *draught);
        let (wl, wl_center) = sal_3dlib::calculate_waterline(&mesh, Vec3 { x: 73.805, y: 0.0, z: min_z }, heel, trim, *draught);
        let (is_xx, is_yy) = sal_3dlib::calculate_inertia(&mesh, Vec3 { x: 73.805, y: 0.0, z: min_z }, heel, trim, *draught);
        let r = is_xx / vol;
        let R = is_yy / vol;
        let z_m = vol_center.z + r;
        let z_M = vol_center.z + R;
        result.push((*draught, vol, vol_center, wl, wl_center, is_xx, is_yy, r, R, z_m, z_M))
    }
    result
}
fn build_draught_steps(mesh: &TriMesh, step: f64) -> Vec<f64> {
    let aabb = mesh.local_aabb();
    let min_z = aabb.mins.z;
    let max_z = aabb.maxs.z;
    let cap = ((max_z - min_z) / step).ceil() as usize + 1;
    let mut out = Vec::with_capacity(cap);
    let mut z = min_z;
    loop {
        if z >= max_z {
            out.push(max_z);
            break;
        }
        out.push(z);
        z += step;
    }
    out
}
fn init_table_2(
    mesh: &TriMesh,
    mut doc: Document, 
    draught_step: f64,
    permeability_coefficient: f64,
    heel: Vec<f64>,
    trim: Vec<f64>,
) -> Document {
    let draught_steps = build_draught_steps(mesh, draught_step);
    for (h, t) in heel.iter().zip(trim.iter()) {
        let hydrostatics = calculate_table(mesh, *h, *t, &draught_steps);
        doc = doc.section(|section| {
            section
                .class("section-2")
            .el(table(), |table| {
                let table = table
                .el(thead(), |thead| {
                    thead
                    .el(tr(), |first_row| {
                        first_row
                            .el(th(), |th| {
                                th
                                    .attr(colspan(), "4")
                                    .text("Крен [град]")
                            })
                            .el(th(), |th| { 
                                th
                                    .text(format!("{:.2}", &h))
                            })
                            .el(th(), |th| {
                                th
                                    .attr(colspan(), "5")
                                    .text("Дифферент [град]")
                            })
                            .el(th(), |th| { 
                                th
                                    .text(format!("{:.2}",&t))
                            })
                    })
                });
                table                
            })
        })
        .section(|section| {
            section
                .class("section-3")
            .el(table(), |table| {
                let mut table = table
                .el(thead(), |thead| { 
                    thead
                    .el(tr(), |first_row| {
                        first_row
                            .el(th(), |th| 
                                th
                                .class("bg-gray")
                                .attr(rowspan(), "3")
                                .raw("Т")
                                .text(" [м]")
                            )
                            .el(th(), |th| 
                                th
                                .class("bg-gray")
                                .attr(rowspan(), "3")
                                .raw("<i>V</i>")
                                .text(" [м³]")
                            )
                            .el(th(), |th| {
                                th
                                .class("bg-gray")
                                .attr(colspan(), "3")
                                .text("Координаты центра объёма")
                            })
                            .el(th(), |th| {
                                th
                                .class("bg-gray")
                                .attr(colspan(), "6")
                                .text("Элементы ватерлинии")
                            })
                            .el(th(), |th| {
                                th
                                .class("bg-gray")
                                .attr(colspan(), "4")
                                .attr(rowspan(), "2")
                                .text("Метацентр")
                            })
                    })
                    .el(tr(), |second_row| {
                        second_row
                            .el(th(), |th| th.class("bg-gray").attr(rowspan(), "2").raw("<i>X</i><sub>C</sub>").text(" [м]"))
                            .el(th(), |th| th.class("bg-gray").attr(rowspan(), "2").raw("<i>Y</i><sub>C</sub>").text(" [м]"))
                            .el(th(), |th| th.class("bg-gray").attr(rowspan(), "2").raw("<i>Z</i><sub>C</sub>").text(" [м]"))
                            .el(th(), |th| th.class("bg-gray").attr(rowspan(), "2").raw("<i>S</i>").text(" [м²]"))
                            .el(th(), |th| th.class("bg-gray").attr(colspan(), "3").text("Координаты центра площади"))
                            .el(th(), |th| th.class("bg-gray").attr(colspan(), "2").text("Момент инерции"))
                    })
                    .el(tr(), |third_row| {
                        third_row
                            .el(th(), |th| th.class("bg-gray").raw("<i>X</i><sub>f</sub>").text(" [м]"))
                            .el(th(), |th| th.class("bg-gray").raw("<i>Y</i><sub>f</sub>").text(" [м]"))
                            .el(th(), |th| th.class("bg-gray").raw("<i>Z</i><sub>f</sub>").text(" [м]"))
                            .el(th(), |th| th.class("bg-gray").raw("<i>IS</i><sub>XX</sub>").text(" [м⁴]"))
                            .el(th(), |th| th.class("bg-gray").raw("<i>IS</i><sub>YY</sub>").text(" [м⁴]"))
                            .el(th(), |th| th.class("bg-gray").raw("<i>r</i>").text(" [м]"))
                            .el(th(), |th| th.class("bg-gray").raw("<i>R</i>").text(" [м]"))
                            .el(th(), |th| th.class("bg-gray").raw("<i>Z</i><sub>m</sub>").text(" [м]"))
                            .el(th(), |th| th.class("bg-gray").raw("<i>Z</i><sub>M</sub>").text(" [м]"))
                    })
                    .el(tr(), |fourth_row| {
                        fourth_row
                            .el(th(), |th| th.class("bg-gray").text("1"))
                            .el(th(), |th| th.class("bg-gray").text("2"))
                            .el(th(), |th| th.class("bg-gray").text("3"))
                            .el(th(), |th| th.class("bg-gray").text("4"))
                            .el(th(), |th| th.class("bg-gray").text("5"))
                            .el(th(), |th| th.class("bg-gray").text("6"))
                            .el(th(), |th| th.class("bg-gray").text("7"))
                            .el(th(), |th| th.class("bg-gray").text("8"))
                            .el(th(), |th| th.class("bg-gray").text("9"))
                            .el(th(), |th| th.class("bg-gray").text("10"))
                            .el(th(), |th| th.class("bg-gray").text("11"))
                            .el(th(), |th| th.class("bg-gray").text("12"))
                            .el(th(), |th| th.class("bg-gray").text("13"))
                            .el(th(), |th| th.class("bg-gray").text("14"))
                            .el(th(), |th| th.class("bg-gray").text("15"))
                    })
                });
                for (
                    i,
                    (
                        draught, vol, vol_center, wl_sq, wl_center, is_xx, is_yy, r, R, z_m, z_M
                    ),
                ) in hydrostatics.iter().enumerate()
                {
                    let first = i == 0;
                    let last = i + 1 == hydrostatics.len();
                    table = table.el(tr(), |row| {
                        row
                            .el(th(), |th| th.class("bg-gray").text(format!("{:.2}", draught)))
                            // Объём
                            .el(th(), |th| th.text((format!("{:.2}", vol * permeability_coefficient))))
                            // Центр объёма
                            .el(th(), |th| th.text((format!("{:.3}", vol_center.x))))
                            .el(th(), |th| th.text((format!("{:.3}", vol_center.y))))
                            .el(th(), |th| th.text((format!("{:.3}", vol_center.z))))
                            // Площадь
                            .el(th(), |th| th.text((format!("{:.2}", wl_sq))))
                            // Центр площади
                            .el(th(), |th| th.text((format!("{:.3}", wl_center.x))))
                            .el(th(), |th| th.text((format!("{:.3}", wl_center.y))))
                            .el(th(), |th| th.text((format!("{:.3}", wl_center.z))))
                            // Моменты инерции
                            .el(th(), |th| th.text((format!("{:.2}", is_xx))))
                            .el(th(), |th| th.text((format!("{:.2}", is_yy))))
                            // Метацентр
                            .el(th(), |th| th.text((format!("{:.2}", r))))
                            .el(th(), |th| th.text((format!("{:.2}", R))))
                            .el(th(), |th| th.text((format!("{:.2}", z_m))))
                            .el(th(), |th| th.text((format!("{:.2}", z_M))))
                    });
                }
                table
            })
        });
    };
    doc
}
pub(crate) fn eval() -> String {
    let permeability_coefficient = 1.0;
    let draught_step = 1.0;
    let heel = vec![0.0, 2.0];
    let trim = vec![0.0, 1.0];
    let style = PathBuf::from("src/test_files/style.css");
    let mesh = sal_3dlib::trimesh::load(&PathBuf::from(format!("src/test_files/N207_Hull.stl")), 1000.0).unwrap();
    init_table_2(
        &mesh,
        init_document(
            &style,
        ), 
        draught_step,
        permeability_coefficient,
        heel, 
        trim
    ).build()
    // init_document(
    //     &style,
    // ).build()
}
