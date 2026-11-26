use std::{path::PathBuf, sync::Arc};
use html_builder::{
    Document, Translation, colspan, table, td, th, tr
};
use sal_3dlib::{HullSlicer};
use parry3d_f64::{
    shape::TriMesh
};
fn init_document(
    style: PathBuf
) -> Document {
    let translation = vec![
        ("Отчёт по масштабу бонжана", "Bonjean curves report"),
        ("Масштаб бонжана", "Bonjean diagram"),
        ("Осадка", "Draft"),
        ("Шпации", "Frame-spacing"),
        ("[м]", "[m]"),
    ].into_iter()
    .map(|(key, value)| (key.to_string(), value.to_string()));
    Document::new()
    .localize(Translation::new(translation))
    .title("Отчёт по масштабу бонжана")
    .style(std::fs::read_to_string(style.clone()).expect("Error to read `style.css` file"))
    .header(|header| header
        .class("main-header")
        .h1(|el| el
            .class("main-title")
            .text("Масштаб бонжана")
        )
    )
}

fn calculate_table_rows(
    samples: Vec<f64>,
    ship_mesh: &TriMesh,
    draught_step: f64,
) -> (Vec<f64>, Vec<f64>, Vec<Vec<(f64,f64)>>) {
    let aabb = ship_mesh.local_aabb();
    let mut samples = samples.clone();
    if aabb.mins.x < samples[0] {
        samples.insert(0,aabb.mins.x);
    } 
    if aabb.maxs.x > samples[samples.len() - 1] {
        samples.push(aabb.maxs.x);
    }
    let mut draught_steps = Vec::new();
    let mut curr_draught = 0.0;
    loop {
        if curr_draught > 15.0 {
            draught_steps.push(15.0);
            break;
        }
        draught_steps.push(curr_draught);
        curr_draught += draught_step
    }
    draught_steps.reverse();
    let ship_slices = HullSlicer::new(Arc::new(ship_mesh.clone())).slice(&samples);
    let mut result_volumes = Vec::new();
    for ship_slice in ship_slices {
        result_volumes.push(ship_slice.calculate_displacements(&draught_steps));
    }
    (samples, draught_steps, result_volumes)
}
fn init_table(
    samples: Vec<f64>,
    ship_mesh: &TriMesh,
    draught_step: f64,
    doc: Document,
) -> Document {
    let (samples, draught_steps, result_volumes) = calculate_table_rows(samples, ship_mesh, draught_step);
    doc.section(|section| section
    .class("section-1")
    .el(table(), |table| {
        let mut table = table
        .class("report-table")
        .el(tr(), |first_row| first_row
            .el(th(), |th| th
                .class("bg-gray")
                .attr(colspan(), "1")
                .text("Осадка")
            )
            .el(th(), |th| th
                    .class("bg-gray")
                    .attr(colspan(), "22")
                    .text("Шпации")
            )
        )
        .el(tr(), |second_row| {
            let mut second_row = second_row;
            second_row = second_row.el(th(), |th| th.text("[м]").class("bg-gray"));
            for i in 1..samples.len() {
                second_row = second_row.el(th(), |th| th.text(format!("{:.2}..{:.2}", samples[i-1], samples[i])));
            }
            second_row
        });
        for (i, draught_step) in draught_steps.iter().enumerate() {
            table = table.el(tr(), |result_row| {
                let mut result_row = result_row;
                result_row = result_row.el(td(), |td| td.text(format!("{:.2}", draught_step)).class("bg-gray"));
                for result_volume in result_volumes.iter() {
                    if let Some((_, volume)) = result_volume.get(i) {
                        result_row = result_row.el(td(), |td| {
                            td.text(format!("{:.2}", volume))
                        });
                    }
                }
                result_row
            });
        }
        table
    }))
}
pub(crate) fn eval() -> String {
    let draught_step = 1.0;
    let style = PathBuf::from("src\\test_files\\style.css");
    let mesh = sal_3dlib::trimesh::load(&PathBuf::from(format!("src\\test_files\\SURF_Sofiya.stl")), 1000.0).unwrap();
    let samples = vec![0.0, 6.5250, 13.0500, 19.5750, 26.1000, 32.6250, 39.1500, 45.6750, 52.2000, 58.7250, 65.2500, 71.7750, 78.3000, 84.8250, 91.3500, 97.875, 104.4000, 110.9250, 117.4500, 123.9750, 130.5000];
    init_table(
        samples,
        &mesh,
        draught_step,
        init_document(style)
    ).build()
}