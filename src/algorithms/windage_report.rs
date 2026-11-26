use std::{fs, path::PathBuf, sync::Arc};
use html_builder::{Document, Translation, br, colspan, li, p, rowspan, table, td, th, thead, tr, ul};
use parry3d_f64::{math::Vec3, shape::TriMesh};
use sal_3dlib::{Plane, WindageProfile, calculate_hydrostatic, position};
///
/// Инициализация отчёта
fn init_document(
    style_path: &PathBuf,
) -> Document {
    let translation = vec![
        // Общие элементы и единицы измерения
        ("Обозначения:", "Nomenclature:"),
        (" [м]", " [m]"),
        (" [м²]", " [m²]"),
        (" [м³]", " [m³]"),
        (" [м⁴]", " [m⁴]"),
        ("Парусность", "Wind Profile"),
        ("Тип", "Type"),

        ("Проекция подводной части корпуса", "Projected area of the underwater hull"),
        (", Осадка судна, [м]", ", Draft, [m]"),
        (", Площадь проекции подводной части корпуса на диаметральную плоскость, [м²]", ", Lateral projected area of the underwater hull on the CL, [m²]"),
        (", Абсцисса центра проекции подводной части корпуса на диаметральную плоскость, [м]", ", Longitudinal center (Abscissa) of lateral projected area on the CL, [m]"),
        (", Аппликата центра проекции подводной части корпуса на диаметральную плоскость, [м]", ", Vertical center of lateral projected area on the CL, [m]"),

        ("Площадь парусности сплошных поверхностей", "Wind area continuous surfaces"),
        (", Площадь парусности сплошных поверхностей, [м²]", ", Wind Area of Continuous Surfaces, [m²]"),
        (", Абсцисса центра парусности сплошных поверхностей, [м]", ", Abscissa of the Wind Area of Continuous Surfaces, [m]"),
        (", Аппликата центра парусности сплошных поверхностей, [м]", ", Vertical of the Wind Area of Continuous Surfaces, [m]"),
        (", Продольный момент площади парусности сплошных поверхностей, [м³]", ", Longitudinal Static Moment of the Area of Continuous Surfaces, [m³]"),
        (", Вертикальный момент площади парусности сплошных поверхностей, [м³]", ", Vertical Static Moment of the Area of Continuous Surfaces, [m³]"),

        ("Площади несплошных поверхностей", "Wind area Discontinuous surfaces"),
        (", Площадь парусности несплошных поверхностей, [м²]", ", Wind Area of Discontinuous Surfaces, [m²]"),
        (", Абсцисса центра парусности несплошных поверхностей, [м]", ", Abscissa of the Wind Area of Discontinuous Surfaces, [m]"),
        (", Аппликата центра парусности несплошных поверхностей, [м]", ", Vertical of the Wind Area of Discontinuous Surfaces, [m]"),
        (", Продольный момент площади парусности несплошных поверхностей, [м³]", ", Longitudinal Static Moment of the Area of Discontinuous Surfaces, [m³]"),
        (", Вертикальный момент площади парусности несплошных поверхностей, [м³]", ", Vertical Static Moment of the Area of Discontinuous Surfaces, [m³]"),
        ("Парусность несплошных поверхностей", "Wind Area of Discontinuous Surfaces"),
        ("Парусность несплошных поверхностей с обледенением half", "Wind Area of Discontinuous Surfaces under icing conditions half"),
        ("Парусность несплошных поверхностей с обледенением full", "Wind Area of Discontinuous Surfaces under icing conditions full"),

        (", Площадь парусности судна, [м²]", ", Ship Wind Area, [m²]"),
        (", Абсцисса центра парусности судна, [м]", ", Abscissa of the Ship Wind Area, [m]"),
        (", Аппликата центра парусности судна, [м]", ", Vertical of the Ship Wind Area above Baseline, [m]"),
        (", Плечо парусности судна, [м]", ", Windage area lever, [m]"),
        (", Продольный момент площади парусности судна, [м³]", ", Longitudinal Static Moment of the Ship Wind Area, [m³]"),
        (", Вертикальный момент площади парусности судна, [м³]", ", Vertical Static Moment of the Ship Wind Area, [m³]"),

        // Заголовки итоговых разделов парусности
        ("Суммарная парусность без обледенения", "Total windage area without icing"),
        ("Суммарная парусность с обледенением half", "Total windage area under icing conditions half"),
        ("Суммарная парусность с обледенением full", "Total windage area under icing conditions full"),
    ]
    .into_iter()
    .map(|(key, val)| (key.to_string(), val.to_string()))
    .collect::<std::collections::HashMap<String, String>>();
    Document::new()
    .localize(Translation::new(translation))
    .title(r#"Парусность"#)
    .style(std::fs::read_to_string(style_path).expect("Error to read `style.css` file"))
    .header(|header| header
        .class("main-header")
        .h1(|el| el
            .class("main-title")
            .text("Парусность")
        )
    )
}
///
/// Расчёт проекции подводной части корпуса
/// Результат:
/// - Площадь проекции подводной части корпуса на диаметральную плоскость
/// - Абсцисса центра проекции подводной части корпуса на диаметральную плоскость
/// - Аппликата центра проекции подводной части корпуса на диаметральную плоскость
fn underwater_hull(
    mesh: &TriMesh,
    draught_min: &f64,
    draught: &f64,
) -> (f64, f64, f64) {
    let windage = WindageProfile::new(Arc::new(mesh.clone()), 91.3, *draught_min, 182.6, 10000);
    let (_, under) = windage.calculate_area(*draught, 0.);
    (under.area, under.center_x, under.center_z)   
}
///
/// Парусность сплошных поверхностей для осадки
/// Результат: 
/// - Площадь парусности сплошных поверхностей
/// - Центр парусности сплошных поверхностей
/// - Продольный момент площади парусности сплошных поверхностей
/// - Вертикальный момент площади парусности сплошных поверхностей
fn windage_cs(
    mesh: &TriMesh,
    draught: &f64,
    draught_min: &f64,
    middle_offset: &f64
) -> (f64, f64, f64, f64, f64) {
    let windage = WindageProfile::new(Arc::new(mesh.clone()), *middle_offset, *draught_min, 182.6, 10000);
    let (upper, _) = windage.calculate_area(*draught, 0.);
    let mv_x_cs = upper.area * upper.center_x;
    let mv_z_cs = upper.area * upper.center_z;
    (upper.area, upper.center_x, upper.center_z, mv_x_cs, mv_z_cs)   
}
///
/// Парусность несплошных поверхностей без обледенения
/// Результат: 
/// - Площадь парусности несплошных поверхностей
/// - Абсцисса центра парусности несплошных поверхностей
/// - Аппликата центра парусности несплошных поверхностей
/// - Продольный момент площади парусности несплошных поверхностей
/// - Вертикальный момент площади парусности несплошных поверхностей
fn windage_ds(
    mesh: &TriMesh,
    draught: &f64,
    draught_min: &f64,
    middle_offset: &f64,
) -> (f64, f64, f64, f64, f64) {
    let (av_cs_min, _, z_cs_min, mv_x_cs_min, _) = windage_cs(mesh, draught, draught_min, middle_offset);
    let av_ds = 0.05 * av_cs_min;
    let mv_z_ds = 0.1 * (av_cs_min * z_cs_min);
    // let mv_x_ds = av_ds * middle_offset;
    let mv_x_ds = mv_x_cs_min;
    let z_ds = mv_z_ds / av_ds;
    let x_ds = mv_x_ds / av_ds;

    (av_ds, x_ds, z_ds, mv_x_ds, mv_z_ds)
}
///
/// Парусность несплошных поверхностей с обледенением half
/// - Площадь парусности несплошных поверхностей с обледенением half
/// - Абсцисса центра парусности несплошных поверхностей с обледенением half
/// - Аппликата центра парусности несплошных поверхностей с обледенением half
/// - Продольный момент площади парусности несплошных поверхностей с обледенением half
/// - Вертикальный момент площади парусности несплошных поверхностей с обледенением half
fn windage_ds_half(
    mesh: &TriMesh,
    draught: &f64,
    draught_min: &f64,
    middle_offset: &f64,
) -> (f64, f64, f64, f64, f64) {
    let (av_cs_min, _, z_cs_min, mv_x_cs_min, _) = windage_cs(mesh, draught, draught_min, middle_offset);
    let av_ds = 0.075 * av_cs_min;
    let mv_z_ds = 0.15 * (av_cs_min * z_cs_min);
    // let mv_x_ds = av_ds * middle_offset;
    let mv_x_ds = mv_x_cs_min;
    let z_ds = mv_z_ds / av_ds;
    let x_ds = mv_x_ds / av_ds;

    (av_ds, x_ds, z_ds, mv_x_ds, mv_z_ds)
}
///
/// Парусность несплошных поверхностей с обледенением full
/// - Площадь парусности несплошных поверхностей с обледенением full
/// - Абсцисса центра парусности несплошных поверхностей с обледенением full
/// - Аппликата центра парусности несплошных поверхностей с обледенением full
/// - Продольный момент площади парусности несплошных поверхностей с обледенением full
/// - Вертикальный момент площади парусности несплошных поверхностей с обледенением full
fn windage_ds_full(
    mesh: &TriMesh,
    draught: &f64,
    draught_min: &f64,
    middle_offset: &f64,
) -> (f64, f64, f64, f64, f64) {
    let (av_cs_min, _, z_cs_min, mv_x_cs_min, _) = windage_cs(mesh, draught, draught_min, middle_offset);
    let av_ds = 0.1 * av_cs_min;
    let mv_z_ds = 0.2 * (av_cs_min * z_cs_min);
    // let mv_x_ds = av_ds * middle_offset;
    let mv_x_ds = mv_x_cs_min;
    let z_ds = mv_z_ds / av_ds;
    let x_ds = mv_x_ds / av_ds;

    (av_ds, x_ds, z_ds, mv_x_ds, mv_z_ds)
}
///
/// Суммарная парусность без обледенения
/// - Площадь парусности судна для текущей осадки
/// - Абсцисса центра парусности для текущей осадки
/// - Аппликата центра парусности для текущей осадки
/// - Продольный момент площади парусности для текущей осадки  
/// - Вертикальный момент площади парусности для текущей осадки
fn windage_sum(
    mesh: &TriMesh,
    draught: &f64,
    draught_min: &f64,
    middle_offset: &f64,
) -> (f64, f64, f64, f64, f64, f64) {
    let windage = WindageProfile::new(Arc::new(mesh.clone()), 91.3, *draught_min, 182.6, 10000);
    let (windage_curr, underwater_curr) = windage.calculate_area(*draught, 0.);
    let mv_x_curr = windage_curr.area * windage_curr.center_x;
    let mv_z_curr = windage_curr.area * windage_curr.center_z;

    // let windage_cs_min = windage_cs(mesh, draught_min, draught_min, middle_offset);
    let windage_ds = windage_ds(mesh, draught_min, draught_min, middle_offset);
    
    // let av_min = windage_cs_min.0 + windage_ds.0;
    // let av = av_min - (windage_curr.area - av_min);
    let av = windage_curr.area + windage_ds.0;
    
    // let mv_x_min = windage_cs_min.3 + windage_ds.3;
    // let mv_x = mv_x_min - (mv_x_curr - mv_x_min);
    let mv_x = mv_x_curr;
    
    // let mv_z_min = windage_cs_min.4 + windage_ds.4;
    // let mv_z = mv_z_min - (mv_z_curr - mv_z_min);
    let mv_z = mv_z_curr + windage_ds.4;

    let x_v = mv_x / av;
    let z_v_bp = mv_z / av;
    let z_v = z_v_bp - underwater_curr.center_z;
    (av, x_v, z_v_bp, z_v, mv_x, mv_z)   
}
///
/// Суммарная парусность с обледенением full
/// - Площадь парусности судна для текущей осадки
/// - Абсцисса центра парусности для текущей осадки
/// - Аппликата центра парусности для текущей осадки
/// - Продольный момент площади парусности для текущей осадки  
/// - Вертикальный момент площади парусности для текущей осадки
fn windage_sum_full(
    mesh: &TriMesh,
    draught: &f64,
    draught_min: &f64,
    middle_offset: &f64,
) -> (f64, f64, f64, f64, f64, f64) {
    let windage = WindageProfile::new(Arc::new(mesh.clone()), 91.3, *draught_min, 182.6, 10000);
    let (windage_curr, underwater_curr) = windage.calculate_area(*draught, 0.);
    let mv_x_curr = windage_curr.area * windage_curr.center_x;
    let mv_z_curr = windage_curr.area * windage_curr.center_z;

    // let windage_cs_min = windage_cs(mesh, draught_min, draught_min, middle_offset);
    let windage_ds = windage_ds_full(mesh, draught_min, draught_min, middle_offset);
    
    // let av_min = windage_cs_min.0 + windage_ds.0;
    // let av = av_min - (windage_curr.area - av_min);
    let av = windage_curr.area + windage_ds.0;
    
    // let mv_x_min = windage_cs_min.3 + windage_ds.3;
    // let mv_x = mv_x_min - (mv_x_curr - mv_x_min);
    let mv_x = mv_x_curr;
    
    // let mv_z_min = windage_cs_min.4 + windage_ds.4;
    // let mv_z = mv_z_min - (mv_z_curr - mv_z_min);
    let mv_z = mv_z_curr + windage_ds.4;

    let x_v = mv_x / av;
    let z_v_bp = mv_z / av;
    let z_v = z_v_bp - underwater_curr.center_z;
    (av, x_v, z_v_bp, z_v, mv_x, mv_z)    
}
///
/// Суммарная парусность с обледенением half
/// - Площадь парусности судна для текущей осадки
/// - Абсцисса центра парусности для текущей осадки
/// - Аппликата центра парусности для текущей осадки
/// - Продольный момент площади парусности для текущей осадки  
/// - Вертикальный момент площади парусности для текущей осадки
fn windage_sum_half(
    mesh: &TriMesh,
    draught: &f64,
    draught_min: &f64,
    middle_offset: &f64,
) -> (f64, f64, f64, f64, f64, f64) {
    let windage = WindageProfile::new(Arc::new(mesh.clone()), 91.3, *draught_min, 182.6, 10000);
    let (windage_curr, underwater_curr) = windage.calculate_area(*draught, 0.);
    let mv_x_curr = windage_curr.area * windage_curr.center_x;
    let mv_z_curr = windage_curr.area * windage_curr.center_z;

    // let windage_cs_min = windage_cs(mesh, draught_min, draught_min, middle_offset);
    let windage_ds = windage_ds_half(mesh, draught_min, draught_min, middle_offset);
    
    // let av_min = windage_cs_min.0 + windage_ds.0;
    // let av = av_min - (windage_curr.area - av_min);
    let av = windage_curr.area + windage_ds.0;

    // let mv_x_min = windage_cs_min.3 + windage_ds.3;
    // let mv_x = mv_x_min - (mv_x_curr - mv_x_min);
    let mv_x = mv_x_curr;
    
    // let mv_z_min = windage_cs_min.4 + windage_ds.4;
    // let mv_z = mv_z_min - (mv_z_curr - mv_z_min);
    let mv_z = mv_z_curr + windage_ds.4;

    let x_v = mv_x / av;
    let z_v_bp = mv_z / av;
    let z_v = z_v_bp - underwater_curr.center_z;
    (av, x_v, z_v_bp, z_v, mv_x, mv_z)   
}
///
/// Формирование таблицы "Проекция подводной части корпуса"
fn projected_area_underwater_hull(
    mesh: &TriMesh,
    mut doc: Document, 
    draughts: &Vec<f64>,
    draught_min: &f64,
) -> Document {
    doc = doc
    .section(|section| {
        section
        .class("section-1")
        .h2(|el| el.text("Проекция подводной части корпуса"))
        .el(p(), |el| el.text("Обозначения:"))
        .el(ul(), |ul| ul
            .el(li(), |li| li.raw("<i>d</i>").text(", Осадка судна, [м]"))
            .el(li(), |li| li.raw("<i>A</i><sub>p</sub>").text(", Площадь проекции подводной части корпуса на диаметральную плоскость, [м²]"))
            .el(li(), |li| li.raw("<i>X</i><sub>p</sub>").text(", Абсцисса центра проекции подводной части корпуса на диаметральную плоскость, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>p</sub>").text(", Аппликата центра проекции подводной части корпуса на диаметральную плоскость, [м]"))
        )
        .el(table(), |table| {
            let mut table = table
            .el(thead(), |thead| { 
                thead
                .el(tr(), |first_row| {
                    first_row
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").text("d").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>A</i><sub>p</sub>").text(" [м²]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>X</i><sub>p</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>p</sub>").text(" [м]"))
                })
            });
            for draught in draughts {
                let underwater_hull = underwater_hull(mesh, draught_min, draught);
                if draught == draught_min {
                    table = table.el(tr(), |row| {
                    row
                        .el(th(), |br| br.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(th(), |th| th.text(format!("{:.2}", underwater_hull.0)))
                        .el(th(), |th| th.text(format!("{:.2}", underwater_hull.1)))
                        .el(th(), |th| th.text(format!("{:.2}", underwater_hull.2)))
                    });
                    continue;
                }
                table = table.el(tr(), |row| {
                    row
                        .el(td(), |th| th.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(td(), |th| th.text(format!("{:.2}", underwater_hull.0)))
                        .el(td(), |th| th.text(format!("{:.2}", underwater_hull.1)))
                        .el(td(), |th| th.text(format!("{:.2}", underwater_hull.2)))
                });
            }
            table
        })
    });
    doc
}
///
/// Формирование таблицы "Площадь парусности сплошных поверхностей"
fn wind_area_continuous_surfaces(
    mesh: &TriMesh,
    mut doc: Document, 
    draughts: &Vec<f64>,
    draught_min: &f64,
    middle_offset: &f64,
) -> Document {
    doc = doc
    .section(|section| {
        section
        .class("section-2")
        .h2(|el| el.text("Площадь парусности сплошных поверхностей"))
        .el(p(), |el| el.text("Обозначения:"))
        .el(ul(), |ul| ul
            .el(li(), |li| li.raw("<i>d</i>").text(", Осадка судна, [м]"))
            .el(li(), |li| li.raw("<i>A</i><sub>v</sub><i>CS</i>").text(", Площадь парусности сплошных поверхностей, [м²]"))
            .el(li(), |li| li.raw("<i>X</i><sub>v</sub><i>CS</i>").text(", Абсцисса центра парусности сплошных поверхностей, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>v</sub><i>CS</i>").text(", Аппликата центра парусности сплошных поверхностей, [м]"))
            .el(li(), |li| li.raw("<i>M</i><sub>x<sub>v</sub></sub><i>CS</i>").text(", Продольный момент площади парусности сплошных поверхностей, [м³]"))
            .el(li(), |li| li.raw("<i>M</i><sub>z<sub>v</sub></sub><i>CS</i>").text(", Вертикальный момент площади парусности сплошных поверхностей, [м³]"))

        )
        .el(table(), |table| {
            let mut table = table
            .el(thead(), |thead| { 
                thead
                .el(tr(), |first_row| {
                    first_row
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").text("d").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>A</i><sub>v</sub><i>CS</i>").text(" [м²]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>X</i><sub>v</sub><i>CS</i>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>v</sub><i>CS</i>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>x<sub>v</sub></sub><i>CS</i>").text(" [м³]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>z<sub>v</sub></sub><i>CS</i>").text(" [м³]"))
                })
            });
            for draught in draughts {
                let continuous_surfaces = windage_cs(mesh, draught, draught_min, middle_offset);
                if draught == draught_min {
                    table = table.el(tr(), |row| {
                    row
                        .el(th(), |td| td.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(th(), |td| td.text(format!("{:.2}", continuous_surfaces.0)))
                        .el(th(), |td| td.text(format!("{:.2}", continuous_surfaces.1)))
                        .el(th(), |td| td.text(format!("{:.2}", continuous_surfaces.2)))
                        .el(th(), |th| th.text(format!("{:.2}", continuous_surfaces.3)))
                        .el(th(), |th| th.text(format!("{:.2}", continuous_surfaces.4)))
                    });
                    continue;
                }
                table = table.el(tr(), |row| {
                    row
                        .el(td(), |td| td.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(td(), |td| td.text(format!("{:.2}", continuous_surfaces.0)))
                        .el(td(), |td| td.text(format!("{:.2}", continuous_surfaces.1)))
                        .el(td(), |td| td.text(format!("{:.2}", continuous_surfaces.2)))

                        .el(td(), |th| th.text(format!("{:.2}", continuous_surfaces.3)))
                        .el(td(), |th| th.text(format!("{:.2}", continuous_surfaces.4)))

                });
            }
            table
        })
    });
    doc
}
///
/// Формирование таблицы "Площади несплошных поверхностей"
fn wind_area_discontinuous_surfaces(
    mesh: &TriMesh,
    mut doc: Document, 
    draught_min: &f64,
    middle_offset: &f64,
) -> Document {
    doc = doc
    .section(|section| {
        section
        .class("section-3")
        .h2(|el| el.text("Площади несплошных поверхностей"))
        .el(p(), |el| el.text("Обозначения:"))
        .el(ul(), |ul| ul
            .el(li(), |li| li.raw("<i>A</i><sub>v</sub><i>DS</i>").text(", Площадь парусности несплошных поверхностей, [м²]"))
            .el(li(), |li| li.raw("<i>X</i><sub>v</sub><i>DS</i>").text(", Абсцисса центра парусности несплошных поверхностей, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>v</sub><i>DS</i>").text(", Аппликата центра парусности несплошных поверхностей, [м]"))
            .el(li(), |li| li.raw("<i>M</i><sub>x<sub>v</sub></sub><i>DS</i>").text(", Продольный момент площади парусности несплошных поверхностей, [м³]"))
            .el(li(), |li| li.raw("<i>M</i><sub>z<sub>v</sub></sub><i>DS</i>").text(", Вертикальный момент площади парусности несплошных поверхностей, [м³]"))
        )
        .el(table(), |table| {
            let mut table = table
            .el(thead(), |thead| { 
                thead
                .el(tr(), |first_row| {
                    first_row
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").text("Тип"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>A</i><sub>v</sub><i>DS</i>"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>X</i><sub>v</sub><i>DS</i>"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>v</sub><i>DS</i>"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>x<sub>v</sub></sub><i>DS</i>"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>z<sub>v</sub></sub><i>DS</i>"))
                })
            });
            let a_v_ds = windage_ds(mesh, draught_min, draught_min, middle_offset);
            table = table.el(tr(), |row| {
                row
                    .el(td(), |th| th.class("bg-gray").text(format!("Парусность несплошных поверхностей")))
                    .el(td(), |th| th.text(format!("{:.2}", a_v_ds.0)))
                    // .el(th(), |th| th.text(format!("{:.2}", a_v_ds.1)))
                    .el(td(), |th| th.text(format!("-")))
                    .el(td(), |th| th.text(format!("{:.2}", a_v_ds.2)))
                    // .el(th(), |th| th.text(format!("{:.2}", a_v_ds.3)))
                    .el(td(), |th| th.text(format!("-")))
                    .el(td(), |th| th.text(format!("{:.2}", a_v_ds.4)))
            });
            let a_v_ds_half = windage_ds_half(mesh, draught_min, draught_min, middle_offset);
            table = table.el(tr(), |row| {
                row
                    .el(td(), |th| th.class("bg-gray").text(format!("Парусность несплошных поверхностей с обледенением half")))
                    .el(td(), |th| th.text(format!("{:.2}", a_v_ds_half.0)))
                    // .el(th(), |th| th.text(format!("{:.2}", a_v_ds_half.1)))
                    .el(td(), |th| th.text(format!("-")))
                    .el(td(), |th| th.text(format!("{:.2}", a_v_ds_half.2)))
                    // .el(th(), |th| th.text(format!("{:.2}", a_v_ds_half.3)))
                    .el(td(), |th| th.text(format!("-")))
                    .el(td(), |th| th.text(format!("{:.2}", a_v_ds_half.4)))
            });
            let a_v_ds_full = windage_ds_full(mesh, draught_min, draught_min, middle_offset);
            table = table.el(tr(), |row| {
                row
                    .el(td(), |th| th.class("bg-gray").text(format!("Парусность несплошных поверхностей с обледенением full")))
                    .el(td(), |th| th.text(format!("{:.2}", a_v_ds_full.0)))
                    // .el(th(), |th| th.text(format!("{:.2}", a_v_ds_full.1)))
                    .el(td(), |th| th.text(format!("-")))
                    .el(td(), |th| th.text(format!("{:.2}", a_v_ds_full.2)))
                    // .el(th(), |th| th.text(format!("{:.2}", a_v_ds_full.3)))
                    .el(td(), |th| th.text(format!("-")))
                    .el(td(), |th| th.text(format!("{:.2}", a_v_ds_full.4)))
            });
            table
        })
    });
    doc
}
///
/// Формирование таблицы "Суммарная парусность без обледенения"
fn total_windage_area_without_icing(
    mesh: &TriMesh,
    mut doc: Document, 
    draughts: &Vec<f64>,
    draught_min: f64,
    middle_offset: f64,
) -> Document {
    doc = doc
    .section(|section| {
        section
        .class("section-4")
        .h2(|el| el.text("Суммарная парусность без обледенения"))
        .el(p(), |el| el.text("Обозначения:"))
        .el(ul(), |ul| ul
            .el(li(), |li| li.raw("<i>d</i>").text(", Осадка судна, [м]"))
            .el(li(), |li| li.raw("<i>A</i><sub>v</sub>").text(", Площадь парусности судна, [м²]"))
            .el(li(), |li| li.raw("<i>X</i><sub>v</sub>").text(", Абсцисса центра парусности судна, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>v</sub><i>BP</i>").text(", Аппликата центра парусности судна, [м]"))
            .el(li(), |li| li.raw("<i>Z</i><sub>v</sub>").text(", Плечо парусности судна, [м]"))
            .el(li(), |li| li.raw("<i>M</i><sub>x<sub>v</sub></sub>").text(", Продольный момент площади парусности судна, [м³]"))
            .el(li(), |li| li.raw("<i>M</i><sub>z<sub>v</sub></sub>").text(", Вертикальный момент площади парусности судна, [м³]"))
        )
        .el(table(), |table| {
            let mut table = table
            .el(thead(), |thead| { 
                thead
                .el(tr(), |first_row| {
                    first_row
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").text("d").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>A</i><sub>v</sub>").text(" [м²]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>X</i><sub>v</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>v</sub><i>BP</i>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>v</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>x<sub>v</sub></sub>").text(" [м³]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>z<sub>v</sub></sub>").text(" [м³]"))
                })
            });
            for draught in draughts {
                let v_ds = windage_sum(mesh, draught, &draught_min, &middle_offset);
                if *draught == draught_min {
                    table = table.el(tr(), |row| {
                    row
                        .el(th(), |br| br.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(th(), |th| th.text(format!("{:.2}", v_ds.0)))
                        .el(th(), |th| th.text(format!("{:.2}", v_ds.1)))
                        .el(th(), |th| th.text(format!("{:.2}", v_ds.2)))

                        .el(th(), |th| th.text(format!("{:.2}", v_ds.3)))
                        .el(th(), |th| th.text(format!("{:.2}", v_ds.4)))

                        .el(th(), |th| th.text(format!("{:.2}", v_ds.5)))
                    });
                    continue;
                }
                table = table.el(tr(), |row| {
                    row
                        .el(td(), |th| th.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(td(), |th| th.text(format!("{:.2}", v_ds.0)))
                        .el(td(), |th| th.text(format!("{:.2}", v_ds.1)))
                        .el(td(), |th| th.text(format!("{:.2}", v_ds.2)))

                        .el(td(), |th| th.text(format!("{:.2}", v_ds.3)))
                        .el(td(), |th| th.text(format!("{:.2}", v_ds.4)))

                        .el(td(), |th| th.text(format!("{:.2}", v_ds.5)))
                });
            }
            table
        })
    });
    doc
}
///
/// Формирование таблицы "Суммарная парусность с обледенением half"
fn total_windage_area_under_icing_conditions_half(
    mesh: &TriMesh,
    mut doc: Document, 
    draughts: &Vec<f64>,
    draught_min: f64,
    middle_offset: f64,
) -> Document {
    doc = doc
    .section(|section| {
        section
        .class("section-4")
        .h2(|el| el.text("Суммарная парусность с обледенением half"))
        .el(table(), |table| {
            let mut table = table
            .el(thead(), |thead| { 
                thead
                .el(tr(), |first_row| {
                    first_row
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").text("d").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>A</i><sub>v</sub>").text(" [м²]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>X</i><sub>v</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>v</sub><i>BP</i>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>v</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>x<sub>v</sub></sub>").text(" [м³]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>z<sub>v</sub></sub>").text(" [м³]"))
                })
            });
            for draught in draughts {
                let v_ds = windage_sum_half(mesh, draught, &draught_min, &middle_offset);
                if *draught == draught_min {
                    table = table.el(tr(), |row| {
                    row
                        .el(th(), |td| td.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(th(), |td| td.text(format!("{:.2}", v_ds.0)))
                        .el(th(), |td| td.text(format!("{:.2}", v_ds.1)))
                        .el(th(), |td| td.text(format!("{:.2}", v_ds.2)))

                        .el(th(), |td| td.text(format!("{:.2}", v_ds.3)))
                        .el(th(), |td| td.text(format!("{:.2}", v_ds.4)))

                        .el(th(), |td| td.text(format!("{:.2}", v_ds.5)))
                    });
                    continue;
                }
                table = table.el(tr(), |row| {
                    row
                        .el(td(), |td| td.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(td(), |td| td.text(format!("{:.2}", v_ds.0)))
                        .el(td(), |td| td.text(format!("{:.2}", v_ds.1)))
                        .el(td(), |td| td.text(format!("{:.2}", v_ds.2)))

                        .el(td(), |td| td.text(format!("{:.2}", v_ds.3)))
                        .el(td(), |td| td.text(format!("{:.2}", v_ds.4)))

                        .el(td(), |td| td.text(format!("{:.2}", v_ds.5)))
                });
            }
            table
        })
    });
    doc
}
///
/// Формирование таблицы "Суммарная парусность с обледенением full"
fn total_windage_area_under_icing_conditions_full(
    mesh: &TriMesh,
    mut doc: Document, 
    draughts: &Vec<f64>,
    draught_min: f64,
    middle_offset: f64,
) -> Document {
    doc = doc
    .section(|section| {
        section
        .class("section-4")
        .h2(|el| el.text("Суммарная парусность с обледенением full"))
        .el(table(), |table| {
            let mut table = table
            .el(thead(), |thead| { 
                thead
                .el(tr(), |first_row| {
                    first_row
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").text("d").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>A</i><sub>v</sub>").text(" [м²]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>X</i><sub>v</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>v</sub><i>BP</i>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>Z</i><sub>v</sub>").text(" [м]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>x<sub>v</sub></sub>").text(" [м³]"))
                        .el(th(), |th| th.class("bg-gray").attr(rowspan(), "1").raw("<i>M</i><sub>z<sub>v</sub></sub>").text(" [м³]"))
                })
            });
            for draught in draughts {
                let v_ds = windage_sum_full(mesh, draught, &draught_min, &middle_offset);
                if *draught == draught_min {
                    table = table.el(tr(), |row| {
                    row
                        .el(th(), |td| td.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(th(), |td| td.text(format!("{:.2}", v_ds.0)))
                        .el(th(), |td| td.text(format!("{:.2}", v_ds.1)))
                        .el(th(), |td| td.text(format!("{:.2}", v_ds.2)))

                        .el(th(), |td| td.text(format!("{:.2}", v_ds.3)))
                        .el(th(), |td| td.text(format!("{:.2}", v_ds.4)))

                        .el(th(), |td| td.text(format!("{:.2}", v_ds.5)))
                    });
                    continue;
                }
                table = table.el(tr(), |row| {
                    row
                        .el(td(), |td| td.class("bg-gray").text(format!("{:.2}", draught)))
                        .el(td(), |td| td.text(format!("{:.2}", v_ds.0)))
                        .el(td(), |td| td.text(format!("{:.2}", v_ds.1)))
                        .el(td(), |td| td.text(format!("{:.2}", v_ds.2)))

                        .el(td(), |td| td.text(format!("{:.2}", v_ds.3)))
                        .el(td(), |td| td.text(format!("{:.2}", v_ds.4)))

                        .el(td(), |td| td.text(format!("{:.2}", v_ds.5)))
                });
            }
            table
        })
    });
    doc
}
pub(crate) fn eval() -> String {
    let draughts = vec![4.0, 5.543, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0];
    let draught_min = 5.543;
    let middle_offset = 91.3;
    // let x_coord = 73.805;
    let style = PathBuf::from("src/test_files/style.css");
    // let dir =  fs::read_dir("src\\test_files\\windage").unwrap();
    // let mut meshes = Vec::new();
    // for entry in dir {
    //     let entry = entry.unwrap(); 
    //     let path = entry.path();
    //     let mesh = sal_3dlib::trimesh::load(&path, 1000.0).unwrap();
    //     meshes.push(mesh);
    // }
    let mesh = sal_3dlib::trimesh::load(&PathBuf::from(format!("src/test_files/SKS_hull.stl")), 1000.0).unwrap();
    total_windage_area_under_icing_conditions_full(
        &mesh, 
    total_windage_area_under_icing_conditions_half(
            &mesh, 
            total_windage_area_without_icing(
                &mesh, 
            wind_area_discontinuous_surfaces(
                    &mesh, 
                wind_area_continuous_surfaces(
                        &mesh, 
                        projected_area_underwater_hull(
                            &mesh,
                            init_document(
                                &style,
                            ), 
                            &draughts,
                            &draught_min,
                        ), 
                        &draughts,
                        &draught_min,
                        &middle_offset
                    ),
                    &draught_min,
                    &middle_offset
                ),
                &draughts, 
                draught_min, 
                middle_offset
            ),
            &draughts, 
            draught_min, 
            middle_offset
        ),
        &draughts, 
        draught_min, 
        middle_offset
    ).build()
    // init_document(
    //     &style,
    // ).build()
}
