use std::path::PathBuf;
use html_builder::{
    Document, Translation, colspan, li, p, rowspan, table, th, thead, tr, ul
};
use parry3d_f64::{
    math::Vec3, 
    shape::TriMesh
};
#[derive(Debug, Clone)]
struct RowMetrics {
    op_distance: f64,
    volume: f64,
    volume_center: Vec3,
    waterline_square: f64,
    waterline_center: Vec3,
    ix: f64,
    iy: f64,
}

#[derive(Debug, Clone)]
struct ReportTables {
    max_volume: f64,
    max_inertia: f64,
    rows: Vec<((f64, f64), Vec<RowMetrics>)>,
}

fn build_draught_steps(
    mesh: &TriMesh, 
    step: f64, 
    heel: f64, 
    trim: f64
) -> Vec<f64> {
    let aabb = mesh.local_aabb();
    let min_z = 
        sal_3dlib::calculate_h_slant(mesh, Vec3 { x: -49.285, y: 5.956, z: 0.0 }, heel, trim);
    let max_z = aabb.maxs.z;
    let cap = ((max_z - min_z) / step).ceil() as usize + 1;
    let mut out = Vec::with_capacity(cap);
    let mut z = min_z;
    while z < max_z {
        out.push(z);
        z += step;
    }
    out.push(max_z);
    println!("{:?}", out);
    out
}

fn compute_row(
    mesh: &TriMesh,
    heel: f64,
    trim: f64,
    draught: f64,
) -> RowMetrics {
    let (volume, volume_center) =
        sal_3dlib::calculate_hydrostatic(mesh, Vec3 { x: -49.285, y: 5.956, z: 0.0 }, heel, trim, draught);
    let (waterline_square, waterline_center) =
        sal_3dlib::calculate_waterline(mesh, Vec3 { x: -49.285, y: 5.956, z: 0.0 }, heel, trim, draught);
    let (ix, iy) =
        sal_3dlib::calculate_inertia(mesh, Vec3 { x: -49.285, y: 5.956, z: 0.0 }, heel, trim, draught);
    if !volume.is_finite() || !ix.is_finite() {
        panic!("Non-finite hydrostatic result")
    }
    RowMetrics { op_distance: draught, volume, volume_center, waterline_square, waterline_center, ix, iy }
}

fn compute_tables(
    mesh: &TriMesh,
    heel: &[f64],
    trim: &[f64],
    draught_step: f64,
) -> ReportTables {
    if heel.len() != trim.len() {
        panic!("heel and trim ranges must have the same length")
    }
    if draught_step <= 0.0 {
        panic!("draught_step must be positive")
    }
    let mut max_volume = 0.0f64;
    let mut max_inertia = 0.0f64;
    let mut rows = Vec::with_capacity(heel.len());
    for (&h, &t) in heel.iter().zip(trim.iter()) {
        let draughts = build_draught_steps(mesh, draught_step, h, t);
        let mut table_rows = Vec::with_capacity(draughts.len());
        for &d in &draughts {
            let m = compute_row(mesh, h, t, d);
            max_volume = max_volume.max(m.volume);
            max_inertia = max_inertia.max(m.ix);
            table_rows.push(m);
        }
        rows.push(((h, t), table_rows));
    }
    ReportTables { max_volume, max_inertia, rows }
}

fn render_document(
    style: PathBuf,
    tables: &ReportTables,
    draught_step: f64,
    mesh_type: String,
    mesh_id: String,
    mesh_name: String,
    permeability_coefficient: f64,
    location_area: (f64,f64),
    full_volume: f64,
) -> Document {
    let style = std::fs::read_to_string(&style).unwrap();
    let translation = vec![
        ("Элементы помещения:", "Tank overview"),
        (
            " Углы и координаты приведены в связанной с судном системе координат. \
                Уровни отсчитываются по оси, проходящей через центр полного объема цистерны.",
            "The angles and coordinates are given in the ship-related coordinate system. \
                The levels are measured along an axis that passes through the center of the tank's total volume."
        ),
        ("Обозначения:", "Nomenclature:"),
        (", Объем, ", ", Volume, "),
        (", Абсцисса центра объема, [м]", ", Longitudinal center of volume, [m]"),
        (", Ордината центра объема, [м]", ", Transverse center of volume, [m]"),
        (", Аппликата центра объема, [м]", ", Vertical center of volume, [m]"),
        (", Площадь свободной поверхности, ", ", Free surface area, "),
        (", Абсцисса центра тяжести площади свободной поверхности, [м]", ", Longitudinal center of gravity of free surface area, [m]"),
        (", Ордината центра тяжести площади свободной поверхности, [м]", ", Transverse center of gravity of free surface area, [m]"),
        (", Аппликата центра тяжести площади свободной поверхности, [м]", ", Vertical center of gravity of free surface area, [m]"),
        (", Поперечный момент инерции площади свободной поверхности, ", ", Transverse moment of inertia of free surface area, "),
        (", Продольный момент инерции площади свободной поверхности, ", ", Longitudinal moment of inertia of free surface area, "),
        ("Район расположения", "Location"),
        (" шп.", " fr."),
        ("Коэффициент проницаемости", "Permeability coefficient"),
        ("Объём нетто цистерны", "Tank's net volume"),
        ("Максимальный момент инерции IX", "Maximum moment of inertia IX"),
        (" [м³]", " [m³]"),
        (" [м]", " [m]"),
        (" [м²]", " [m²]"),
        (" [м⁴]", " [m⁴]"),
        ("Крен [град]", "Roll [degree]"),
        ("Дифферент [град]", "Trim [degree]"),
        ("Уровень", "Level"),
        ("Координаты центра объёма", "Coordinates of the center of volume"),
        ("Элементы свободной поверхности", "Free surface elements"),
        ("от нижней точки помещения [м]", "from the lowest point of compartment [m]"),
        ("от ОП [м]", "from BL [m]"),
        ("Координаты центра площади", "Coordinates of the center of area"),
        ("Момент инерции", "Moment of inertia"),
    ].into_iter()
    .map(|(key, val)| (key.to_string(), val.to_string()));
    let mut doc = Document::new()
        .localize(Translation::new(translation))
        .title("Отчёт по элементам помещений")
        .style(style)
        .header(|h| h
            .class("main-header")
            .h1(|el| el
                .class("main-title")
                .text(
                    "Элементы помещения:"
                )
                .text(format!(r#" {} {} {}"#,
                    mesh_type, mesh_id, mesh_name
                ))
            )
            .text(|el| el.text(
                " Углы и координаты приведены в связанной с судном системе координат. \
                    Уровни отсчитываются по оси, проходящей через центр полного объема цистерны."
            ))
            .el(p(), |el| el.text("Обозначения:"))
            .el(ul(), |ul| ul
                .el(li(), |li| li.raw( "<i>V</i><sub>i</sub>" ).text( ", Объем, " ).text(" [м³]"))
                .el(li(), |li| li.raw( "<i>X</i>" ).text( ", Абсцисса центра объема, [м]" ))
                .el(li(), |li| li.raw( "<i>Y</i>" ).text( ", Ордината центра объема, [м]" ))
                .el(li(), |li| li.raw( "<i>Z</i>" ).text( ", Аппликата центра объема, [м]" ))
                .el(li(), |li| li.raw( "<i>S</i><sub>f</sub>" ).text( ", Площадь свободной поверхности, " ).text(" [м²]"))
                .el(li(), |li| li.raw( "<i>X</i><sub>f</sub>" ).text( ", Абсцисса центра тяжести площади свободной поверхности, [м]"))
                .el(li(), |li| li.raw( "<i>Y</i><sub>f</sub>" ).text( ", Ордината центра тяжести площади свободной поверхности, [м]"))
                .el(li(), |li| li.raw( "<i>Z</i><sub>f</sub>" ).text( ", Аппликата центра тяжести площади свободной поверхности, [м]"))
                .el(li(), |li| li.raw( "<i>IX</i>" ).text( ", Поперечный момент инерции площади свободной поверхности, " ).text(" [м⁴]"))
                .el(li(), |li| li.raw( "<i>IY</i>" ).text( ", Продольный момент инерции площади свободной поверхности, " ).text(" [м⁴]"))
            )
        );
    doc = render_table_meta(doc, full_volume, tables.max_inertia, permeability_coefficient, location_area);
    doc = render_table_per_angle(doc, draught_step, permeability_coefficient, tables);
    doc
}

fn render_table_meta(
    doc: Document,
    full_volume: f64,
    max_inertia: f64,
    permeability_coefficient: f64,
    location_area: (f64,f64),
) -> Document {
    let net_volume = full_volume * permeability_coefficient;
    doc.section(|s| s
        .class("section-1")
        .h2(|el| el.class("section-1-h2"))
        .el(table(), |t| t
            .el(thead(), |th_| th_
                .el(tr(), |r| r
                    .el(th(), |c| c.text("Район расположения"))
                    .el(th(), |c| c.text(format!("{:.2}..{:.2}", location_area.0, location_area.1)).text(" шп."))
                )
                .el(tr(), |r| r
                    .el(th(), |c| c.class("bg-gray").text("Коэффициент проницаемости"))
                    .el(th(), |c| c.class("bg-gray").text(format!("{:.2}", permeability_coefficient)))
                )
                .el(tr(), |r| r
                    .el(th(), |c| c.text("Объём нетто цистерны"))
                    .el(th(), |c| c.text(format!("{:.2}", net_volume)).text(" [м³]"))
                )
                .el(tr(), |r| r
                    .el(th(), |c| c.class("bg-gray").text("Максимальный момент инерции IX"))
                    .el(th(), |c| c.class("bg-gray").text(format!("{:.2}", max_inertia)).text(" [м⁴]"))
                )
            )
        )
    )
}

fn render_table_per_angle(
    mut doc: Document,
    draught_step: f64,
    permeability_coefficient: f64,
    tables: &ReportTables,
) -> Document {
    for ((heel, trim), rows) in &tables.rows {
        doc = doc
            .section(|s| s
                .class("section-2")
                .el(table(), |t| t.el(thead(), |th_| th_
                    .el(tr(), |r| r
                        .el(th(), |c| c.attr(colspan(), "4").text("Крен [град]"))
                        .el(th(), |c| c.text(format!("{:.2}", heel)))
                        .el(th(), |c| c.attr(colspan(), "5").text("Дифферент [град]"))
                        .el(th(), |c| c.text(format!("{:.2}", trim)))
                    )
                ))
            )
            .section(|s| s
                .class("section-3")
                .el(table(), |t| {
                    let mut t = render_per_angle_header(t);
                    let n = rows.len();
                    let mut prev_op = None;
                    for (i, row) in rows.iter().enumerate() {
                        let first = i == 0;
                        let last = i + 1 == n;
                        let v  = |s: String| if first { "-".into() } else { s };
                        let wl = |s: String| if first || last { "-".into() } else { s };
                        let level = |prev_op: Option<f64>, curr_op: f64, draught_step: f64, i: f64| if prev_op.is_none() { 0.0 } else { draught_step * (i - 1.0) + curr_op - prev_op.unwrap() };
                        let volume_net = row.volume * permeability_coefficient;
                        t = t.el(tr(), |tr_| tr_
                            .el(th(), |c| c.class("bg-gray").text(format!("{:.2}",level(prev_op, row.op_distance, draught_step, i as f64))))
                            .el(th(), |c| c.text(format!("{:.2}", row.op_distance)))
                            .el(th(), |c| c.text(v(format!("{:.2}", volume_net))))
                            .el(th(), |c| c.text(v(format!("{:.3}", row.volume_center.x))))
                            .el(th(), |c| c.text(v(format!("{:.3}", row.volume_center.y))))
                            .el(th(), |c| c.text(v(format!("{:.3}", row.volume_center.z))))
                            .el(th(), |c| c.text(wl(format!("{:.2}", row.waterline_square))))
                            .el(th(), |c| c.text(wl(format!("{:.3}", row.waterline_center.x))))
                            .el(th(), |c| c.text(wl(format!("{:.3}", row.waterline_center.y))))
                            .el(th(), |c| c.text(wl(format!("{:.3}", row.waterline_center.z))))
                            .el(th(), |c| c.text(wl(format!("{:.2}", row.ix))))
                            .el(th(), |c| c.text(wl(format!("{:.2}", row.iy))))
                        );
                        prev_op = Some(row.op_distance);
                    }
                    t
                })
            );
    }
    doc
}
fn render_per_angle_header(t: html_builder::Element) -> html_builder::Element {
    t
    .el(tr(), |r| r
        .el(th(), |c| c.class("bg-gray").attr(colspan(), "2").text("Уровень"))
        .el(th(), |c| c.class("bg-gray").attr(rowspan(), "3").raw( "<i>V</i><sub>i</sub>" ).text(" [м³]"))
        .el(th(), |c| c.class("bg-gray").attr(colspan(), "3").text("Координаты центра объёма"))
        .el(th(), |c| c.class("bg-gray").attr(colspan(), "6").text("Элементы свободной поверхности"))
    )
    .el(tr(), |r| r
        .el(th(), |c| c.class("bg-gray").attr(rowspan(), "2").text("от нижней точки помещения [м]"))
        .el(th(), |c| c.class("bg-gray").attr(rowspan(), "2").text("от ОП [м]"))
        .el(th(), |c| c.class("bg-gray").attr(rowspan(), "2").text("X").text(" [м]"))
        .el(th(), |c| c.class("bg-gray").attr(rowspan(), "2").text("Y").text(" [м]"))
        .el(th(), |c| c.class("bg-gray").attr(rowspan(), "2").text("Z").text(" [м]"))
        .el(th(), |c| c.class("bg-gray").attr(rowspan(), "2").raw( "<i>S</i><sub>f</sub> ").text(" [м²]"))
        .el(th(), |c| c.class("bg-gray").attr(colspan(), "3").text("Координаты центра площади"))
        .el(th(), |c| c.class("bg-gray").attr(colspan(), "2").text("Момент инерции"))
    )
    .el(tr(), |r| r
        .el(th(), |c| c.class("bg-gray").raw( "<i>X</i><sub>f</sub>").text(" [м]"))
        .el(th(), |c| c.class("bg-gray").raw( "<i>Y</i><sub>f</sub>").text(" [м]"))
        .el(th(), |c| c.class("bg-gray").raw( "<i>Z</i><sub>f</sub>").text(" [м]"))
        .el(th(), |c| c.class("bg-gray").text("IX").text(" [м⁴]"))
        .el(th(), |c| c.class("bg-gray").text("IY").text(" [м⁴]"))
    )
    .el(tr(), |r| r
        .el(th(), |c| c.class("bg-gray").text("1"))
        .el(th(), |c| c.class("bg-gray").text("2"))
        .el(th(), |c| c.class("bg-gray").text("3"))
        .el(th(), |c| c.class("bg-gray").text("4"))
        .el(th(), |c| c.class("bg-gray").text("5"))
        .el(th(), |c| c.class("bg-gray").text("6"))
        .el(th(), |c| c.class("bg-gray").text("7"))
        .el(th(), |c| c.class("bg-gray").text("8"))
        .el(th(), |c| c.class("bg-gray").text("9"))
        .el(th(), |c| c.class("bg-gray").text("10"))
        .el(th(), |c| c.class("bg-gray").text("11"))
        .el(th(), |c| c.class("bg-gray").text("12"))
    )
}

pub(crate) fn eval() -> String {
    let style = PathBuf::from("src\\test_files\\style.css");
    let mesh = sal_3dlib::trimesh::load(&PathBuf::from(format!("src\\test_files\\305_P.stl")), 1.0).unwrap();
    let heel = vec![0.0, 5.0];
    let trim = vec![0.0, 0.0];
    let draught_step = 0.5;
    let mesh_type = String::from("Тип танка");
    let mesh_id = String::from("ID");
    let mesh_name = String::from("Наименование танка");
    let permeability_coefficient = 1.0;
    let location_area = (0.0, 0.0);
    let tables = compute_tables(&mesh, &heel, &trim, draught_step);
    render_document(style, &tables, draught_step, mesh_type, mesh_id, mesh_name, permeability_coefficient, location_area, tables.max_volume).build()
}