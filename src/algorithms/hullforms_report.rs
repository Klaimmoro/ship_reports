use std::path::PathBuf;
use html_builder::{Document, Translation, colspan, li, p, rowspan, table, th, thead, tr, ul};
use parry3d_f64::{math::Vec3, shape::TriMesh};

fn init_document(
    style_path: &PathBuf,
) -> Document {
    let translation = vec![
        ("Осадка", "Draft"),
        ("Координаты центра объёма", "Coordinates of the Center of Buoyancy"),
        ("Элементы ватерлинии", "Elements of Waterline"),
        ("Коэффциенты полноты", "Hull Form Coefficients"),
        ("Осадка судна", "Draft"),
        (" [м]", " [m]"),
        (" [м³]", " [m³]"),
        (" [м²]", " [m²]"),
        (" [м⁴]", " [m⁴]"),
        ("Т [м]", "T [m]"),
        ("V [м³]", "V [m³]"),
        (", Длина судна по ватерлинию,", ", Length on Waterline,"),
        (", Ширина судна по ватерлинию,", ", Beam on Waterline,"),
        ("Элементы теоретического чертежа", "Hull Form"),
        ("Обозначения:", "Nomenclature:"),
        (", Осадка судна, [м]", ", Draft, [m]"),
        (", Объемное водоизмещение,", ", Volume Displacement,"),
        (", Абсцисса центра величины, [м]", ", Longitudinal Center of Buoyancy, [m]"),
        (", Ордината центра величины, [м]", ", Transverse Center of Buoyancy, [m]"),
        (", Аппликата центра величины, [м]", ", Vertical Center of Buoyancy, [m]"),
        (", Площадь ватерлинии,", ", Waterplane Area,"),
        (", Длина судна по ватерлинию,", ", Length on Waterline,"),
        (", Ширина судна по ватерлинию,", ", Beam on Waterline,"),
        (", Абсцисса центра тяжести площади ватерлинии, [м]", ", Longitudinal Center of Floatation, [m]"),
        (", Ордината центра тяжести площади ватерлинии, [м]", ", Transverse Center of Floatation, [m]"),
        (", Аппликата центра тяжести площади ватерлинии, [м]", ", Vertical Center of Floatation, [m]"),
        (", Коэффициент общей полноты", ", Block Coefficient"),
        (", Коэффициент полноты площади ватерлинии", ", Waterplane Area Coefficient"),
        (", Коэффициент полноты мидель-шпангоута", ", Midship Section Area Coefficient"),
        (", Коэффициент полноты диаметрального батокса", ", Lateral Area Ratio"),
    ].into_iter()
    .map(|(key, val)| (key.to_string(), val.to_string()));
    Document::new()
    // .localize(Translation::new(translation))
    .title(r#"Элементы теоретического чертежа"#)
    .style(std::fs::read_to_string(style_path).expect("Error to read `style.css` file"))
    .header(|header| header
        .class("main-header")
        .h1(|el| el
            .class("main-title")
            .text("Элементы теоретического чертежа")
        )
        .el(p(), |el| el.text("Обозначения:"))
        .el(ul(), |ul| ul
            .el(li(), |li| li.raw("<i>T</i>").text(", Осадка судна, [м]"))
            .el(li(), |li| li.raw("<i>V</i>").text(", Объемное водоизмещение,").text(" [м³]"))
            .el(li(), |li| li.raw("<i>X</i><sub>C</sub>").text(", Абсцисса центра величины, [м]"))
            .el(li(), |li| li.raw("<i>Y</i><sub>C</sub>").text(", Ордината центра величины, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>C</sub>").text(", Аппликата центра величины, [м]"))
            .el(li(), |li| li.raw("<i>S</i>").text(", Площадь ватерлинии,").text(" [м²]"))
            .el(li(), |li| li.raw("<i>L</i><sub>WL</sub>").text(", Длина судна по ватерлинию,").text(" [м]"))
            .el(li(), |li| li.raw("<i>B</i><sub>WL</sub>").text(", Ширина судна по ватерлинию,").text(" [м]"))
            .el(li(), |li| li.raw("<i>X</i><sub>f</sub>").text(", Абсцисса центра тяжести площади ватерлинии, [м]"))
            .el(li(), |li| li.raw("<i>Y</i><sub>f</sub>").text(", Ордината центра тяжести площади ватерлинии, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>f</sub>").text(", Аппликата центра тяжести площади ватерлинии, [м]"))
            .el(li(), |li| li.raw("<i>δ</i>").text(", Коэффициент общей полноты"))
            .el(li(), |li| li.raw("<i>α</i>").text(", Коэффициент полноты площади ватерлинии"))
            .el(li(), |li| li.raw("<i>β</i>").text(", Коэффициент полноты мидель-шпангоута"))
            .el(li(), |li| li.raw("<i>ϕ</i>").text(", Коэффициент полноты диаметрального батокса"))
        )
    )
}
fn calculate_table(
    mesh: &TriMesh,
    draught: &f64,
    x_coord: f64,
) -> (f64, Vec3, f64, f64, f64, Vec3, f64, f64, f64, f64) {
    let (vol, vol_center) = sal_3dlib::calculate_hydrostatic(&mesh, Vec3 { x: 0.0, y: 0.0, z: 0.0 }, 0.0, 0.0, *draught);
    let (wl, wl_center) = sal_3dlib::calculate_waterline(&mesh, Vec3 { x: 0.0, y: 0.0, z: 0.0 }, 0.0, 0.0, *draught);
    let (l_wl, b_wl) = sal_3dlib::calculate_waterline_size(&mesh, *draught);
    let aabb_mesh = sal_3dlib::calculate_aabb(&mesh, Vec3 { x: 0.0, y: 0.0, z: 0.0 }, 0.0, 0.0, *draught);
    let delta = vol / (aabb_mesh.0 * aabb_mesh.1 * aabb_mesh.2);
    let alpha = wl / (l_wl * b_wl);
    let cross_section = sal_3dlib::calculate_cross_section(&mesh, x_coord, *draught);
    let beta = cross_section.0 / (cross_section.1 * cross_section.2);
    let buttock_section = sal_3dlib::calculate_buttock_section(&mesh, 0.0, *draught);
    let phi = buttock_section.0 / (buttock_section.1 * buttock_section.2);
    (vol, vol_center, wl, l_wl, b_wl, wl_center, delta, alpha, beta, phi)
}
fn init_table_2(
    mesh: &TriMesh,
    mut doc: Document, 
    draughts: Vec<f64>,
    x_coord: f64,
) -> Document {
    doc = doc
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
                            .attr(colspan(), "2")
                            .text("Осадка")
                        )
                        .el(th(), |th| 
                            th
                            .class("bg-gray")
                            .attr(colspan(), "3")
                            .text("Координаты центра объёма")
                        )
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
                            .text("Коэффциенты полноты")
                        })
                })
                .el(tr(), |second_row| {
                    second_row
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").text("T").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").text("V").text(" [м³]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>X</i><sub>C</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Y</i><sub>C</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>C</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>S</i>").text(" [м²]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>L</i><sub>WL</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>B</i><sub>WL</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>X</i><sub>f</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Y</i><sub>f</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>f</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>δ</i>"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>α</i>"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>β</i>"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>ϕ</i>"))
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
            for draught in draughts
            {
                let calculations = calculate_table(mesh, &draught, x_coord);
                table = table.el(tr(), |row| {
                    row
                        .el(th(), |th| th.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(th(), |th| th.text(format!("{:.2}", calculations.0) ))

                        .el(th(), |th| th.text(format!("{:.3}", calculations.1.x) ))
                        .el(th(), |th| th.text(format!("{:.3}", calculations.1.y) ))
                        .el(th(), |th| th.text(format!("{:.3}", calculations.1.z) ))

                        .el(th(), |th| th.text(format!("{:.2}", calculations.2)))

                        .el(th(), |th| th.text(format!("{:.2}", calculations.3)))
                        .el(th(), |th| th.text(format!("{:.2}", calculations.4)))

                        .el(th(), |th| th.text(format!("{:.3}", calculations.5.x)))
                        .el(th(), |th| th.text(format!("{:.3}", calculations.5.y)))
                        .el(th(), |th| th.text(format!("{:.3}", calculations.5.z)))

                        .el(th(), |th| th.text(format!("{:.3}", calculations.6)))
                        .el(th(), |th| th.text(format!("{:.3}", calculations.7)))
                        .el(th(), |th| th.text(format!("{:.3}", calculations.8)))
                        .el(th(), |th| th.text(format!("{:.3}", calculations.9)))
                });
            }
            table
        })
    });
    doc
}
pub(crate) fn eval() -> String {
    let draughts = vec![2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0];
    let x_coord = 73.805;
    let style = PathBuf::from("src\\test_files\\style.css");
    let mesh = sal_3dlib::trimesh::load(&PathBuf::from(format!("src\\test_files\\JAPAN.stl")), 1000.0).unwrap();
    init_table_2(
        &mesh,
        init_document(
            &style,
        ), 
        draughts,
        x_coord,
    ).build()
    // init_document(
    //     &style,
    // ).build()
}
