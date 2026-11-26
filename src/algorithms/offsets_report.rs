use std::{cmp, path::PathBuf};
use html_builder::{Document, Translation, br, colspan, rowspan, table, th, thead, tr};
use parry3d_f64::{math::Vec3, shape::TriMesh};
use sal_3dlib::{Plane, get_cross};

fn init_document(
    style_path: &PathBuf,
) -> Document {
    let translation = vec![
        ("Таблица координат теоретического чертежа", "Offsets table"),
        ("Шпангоуты [м]", "Station [m]"),
        ("Координаты полушироты для [м]", "The Coordinates of the Half Breadth for [m]"),
        ("Координаты высот для [м]", "The Coordinates of the Height for [m]"),
        ("Линия главной палубы", "Main Deck Line"),
        ("Линия скулы", "Chine Line"),
        (" ВЛ", " WL"),
        (" батокс", " BKL")
    ]
    .into_iter()
    .map(|(key, val)| (key.to_string(), val.to_string()))
    .collect::<std::collections::HashMap<String, String>>();
    Document::new()
    // .localize(Translation::new(translation))
    .title("Таблица координат теоретического чертежа")
    .style(std::fs::read_to_string(style_path).expect("Error to read `style.css` file"))
    .header(|header| header
        .class("main-header")
        .h1(|el| el
            .class("main-title")
            .text("Таблица координат теоретического чертежа")
        )
    )
}
pub fn interpolate_intersection(chine_line: &[Vec3], x_frame: f64) -> Option<Vec3> {
    if chine_line.len() < 2 {
        return None;
    }
    for i in 0..chine_line.len() - 1 {
        let p1 = chine_line[i];
        let p2 = chine_line[i + 1];
        if (p1.x <= x_frame && p2.x >= x_frame) || (p2.x <= x_frame && p1.x >= x_frame) {
            if (p2.x - p1.x).abs() < f64::EPSILON {
                return Some(Vec3 { x: x_frame, y: p1.y, z: p1.z });
            }
            let t = (x_frame - p1.x) / (p2.x - p1.x);
            let y_interp = p1.y + t * (p2.y - p1.y);
            let z_interp = p1.z + t * (p2.z - p1.z);
            return Some(Vec3 {
                x: x_frame,
                y: y_interp,
                z: z_interp,
            });
        }
    }
    None
}
fn calculate_waterline_intersect(mesh: &TriMesh, z_coord: f64, sample: f64) -> Vec<Vec3> {
    let cross_plane = Plane::from_point_and_normal(Vec3::new(sample, 0., 0.), Vec3::X);    
    let sliced_mesh = cross_plane.slice_mesh(mesh);
    let mut res = get_cross(Vec3::new(0.0, 0.0, z_coord), Vec3::new(0.0, 0.0, 1.0), &sliced_mesh.waterline_edges);
    res.retain(|intersection| intersection.x == sample && intersection.z == z_coord);
    res.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap_or(cmp::Ordering::Equal));
    res.dedup_by(|a, b| (a.y - b.y).abs() < 0.001);
    res
}
fn init_table_waterlines(
    mesh: &TriMesh,
    waterlines: &Vec<f64>,
    samples: &Vec<f64>,
    cheekbone_lines: &[Vec3],
    upper_deck_lines: &[Vec3],
    mut doc: Document, 
) -> Document {
    doc = doc.section(|section| {
        section
            .class("section-2")
        .el(table(), |table| {
            let mut table = 
            table
            .el(thead(), |thead| {
                thead
                .el(tr(), |first_row| {
                    let first_row = first_row
                    .el(th(), |th| {
                        th
                            .class("bg-gray")
                            .attr(rowspan(), "2")
                            .text("Шпангоуты [м]")
                    })
                    .el(th(), |th| {
                        th
                            .class("bg-gray")
                            .attr(colspan(), waterlines.len() + 2)
                            .text("Координаты полушироты для [м]")
                    });
                    first_row
                })
                .el(tr(), |second_row| {
                    let mut second_row = second_row;
                    for waterline in waterlines {
                        second_row = second_row.el(th(), |th| {
                            th
                                .class("bg-gray")
                                .text(format!("{:.3}", waterline))
                                .text(" ВЛ")
                        });
                    }
                    second_row
                        .el(th(), |th| th.class("bg-gray").text("Линия главной палубы"))
                        .el(th(), |th| th.class("bg-gray").text("Линия скулы"))
                })
            });
            let format_width = |s: Option<Vec3>| {
                s.map_or("-".to_string(), |v| format!("{:.3}", v.y))
            };
            for sample in samples {
                table = table.el(tr(), |row| {
                    let mut row = row.el(th(), |th| th.class("bg-gray").text(format!("{:.3}", sample)));
                    for waterline in waterlines {
                        let intersect_waterline = calculate_waterline_intersect(mesh, *waterline, *sample);
                        if intersect_waterline.is_empty() {
                            row = row.el(th(), |th| {
                                th
                                    .text(format!("-"))
                            });                           
                        } else {
                            row = row.el(th(), |th| {
                                let mut current_th = th;
                                for (i, intersect) in intersect_waterline.iter().enumerate() {
                                    if i > 0 {
                                        current_th = current_th.el(br(), |b| b); // Добавляем тег <br> перед следующей строкой
                                    }
                                    current_th = current_th.text(format!(" {:.3} ", intersect.y));
                                }
                                current_th
                            });
                        }
                    }
                    let cheekbone_intersect = interpolate_intersection(cheekbone_lines, *sample);
                    let upper_line_intersect = interpolate_intersection(upper_deck_lines, *sample);
                    row.el(th(), |th| th.text(format_width(upper_line_intersect)))
                        .el(th(), |th| th.text(format_width(cheekbone_intersect)))
                });
            }
            table                
        })
    });
    doc
}
fn calculate_buttock_intersect(mesh: &TriMesh, y_coord: f64, sample: f64) -> Vec<Vec3> {
    let cross_plane = Plane::from_point_and_normal(Vec3::new(sample, 0., 0.), Vec3::X);    
    let sliced_mesh = cross_plane.slice_mesh(mesh);
    let mut res = get_cross(Vec3::new(0.0, y_coord, 0.0), Vec3::new(0.0, 1.0, 0.0), &sliced_mesh.waterline_edges);
    res.retain(|intersection| intersection.x == sample && intersection.y == y_coord);
    res.sort_by(|a, b| a.z.partial_cmp(&b.z).unwrap_or(cmp::Ordering::Equal));
    res.dedup_by(|a, b| (a.z - b.z).abs() < 0.001);
    res
}
fn init_table_buttocks(
    mesh: &TriMesh,
    buttocks: &Vec<f64>,
    samples: &Vec<f64>,
    cheekbone_lines: &[Vec3],
    upper_deck_lines: &[Vec3],
    mut doc: Document, 
) -> Document {
    doc = doc.section(|section| {
        section
            .class("section-2")
        .el(table(), |table| {
            let mut table = 
            table
            .el(thead(), |thead| {
                thead
                .el(tr(), |first_row| {
                    let first_row = first_row
                    .el(th(), |th| {
                        th
                            .class("bg-gray")
                            .attr(rowspan(), "2")
                            .text("Шпангоуты [м]")
                    })
                    .el(th(), |th| {
                        th
                            .class("bg-gray")
                            .attr(colspan(), buttocks.len() + 2)
                            .text("Координаты высот для [м]")
                    });
                    first_row
                })
                .el(tr(), |second_row| {
                    let mut second_row = second_row;
                    for waterline in buttocks {
                        second_row = second_row.el(th(), |th| {
                            th
                                .class("bg-gray")
                                .text(format!("{:.3}", waterline))
                                .text(" батокс")
                        });
                    }
                    second_row
                        .el(th(), |th| th.class("bg-gray").text("Линия главной палубы"))
                        .el(th(), |th| th.class("bg-gray").text("Линия скулы"))
                })
            });
            let format_height = |s: Option<Vec3>| {
                s.map_or("-".to_string(), |v| format!("{:.3}", v.z))
            };
            for sample in samples {
                table = table.el(tr(), |row| {
                    let mut row = row.el(th(), |th| th.class("bg-gray").text(format!("{:.3}", sample)));
                    for buttocks in buttocks {
                        let intersect_buttocks = calculate_buttock_intersect(mesh, *buttocks, *sample);
                        if intersect_buttocks.is_empty() {
                            row = row.el(th(), |th| {
                                th
                                    .text(format!("-"))
                            });                           
                        } else {
                            row = row.el(th(), |th| {
                                let mut current_th = th;
                                for (i, intersect) in intersect_buttocks.iter().enumerate() {
                                    if i > 0 {
                                        current_th = current_th.el(br(), |b| b);
                                    }
                                    current_th = current_th.text(format!(" {:.3} ", intersect.z));
                                }
                                current_th
                            });
                        }
                    }
                    let cheekbone_intersect = interpolate_intersection(cheekbone_lines, *sample);
                    let upper_line_intersect = interpolate_intersection(upper_deck_lines, *sample);
                    row.el(th(), |th| th.text(format_height(upper_line_intersect)))
                        .el(th(), |th| th.text(format_height(cheekbone_intersect)))
                });
            }
            table                
        })
    });
    doc
}
pub(crate) fn eval() -> String {
    let mut samples = vec![0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 18.5, 19.0, 19.5, 20.0];
    for sample in &mut samples {
        *sample *= 8.45;
    }
    let waterlines = vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0];
    let buttocks = vec![0.0, 5.0, 10.0, 15.0, 20.0];
    let upper_deck_lines: [Vec3; 25] = [
        Vec3::new(0.000, 23.000, 13.500),
        Vec3::new(4.225, 23.000, 13.500),
        Vec3::new(8.450, 23.000, 13.500),
        Vec3::new(12.675, 23.000, 13.500),
        Vec3::new(16.900, 23.000, 13.500),
        Vec3::new(25.350, 23.000, 13.500),
        Vec3::new(33.800, 23.000, 13.500),
        Vec3::new(42.250, 23.000, 13.500),
        Vec3::new(50.700, 23.000, 13.500),
        Vec3::new(59.150, 23.000, 13.500),
        Vec3::new(67.600, 23.000, 13.500),
        Vec3::new(76.050, 23.000, 13.500),
        Vec3::new(84.500, 23.000, 13.500),
        Vec3::new(92.950, 23.000, 13.500),
        Vec3::new(101.400, 23.000, 13.500),
        Vec3::new(109.850, 23.000, 13.500),
        Vec3::new(118.300, 23.000, 16.542),
        Vec3::new(126.750, 23.000, 20.600),
        Vec3::new(135.200, 23.000, 20.600),
        Vec3::new(143.650, 23.000, 20.600),
        Vec3::new(152.100, 23.000, 20.600),
        Vec3::new(156.325, 23.000, 20.600),
        Vec3::new(160.550, 23.000, 20.600),
        Vec3::new(164.775, 23.000, 20.600),
        Vec3::new(169.000, 20.700, 20.600),
    ];
    let cheekbone_lines: Vec<Vec3> = vec![
        Vec3::new(0.000, 23.000, 7.400),
        Vec3::new(4.225, 23.000, 6.135),
        Vec3::new(8.450, 23.000, 4.870),
        Vec3::new(12.675, 23.000, 3.605),
        Vec3::new(16.900, 23.000, 2.400),
        Vec3::new(25.350, 23.000, 2.400),
        Vec3::new(33.800, 23.000, 2.400),
        Vec3::new(42.250, 23.000, 2.400),
        Vec3::new(50.700, 23.000, 2.400),
        Vec3::new(59.150, 23.000, 2.400),
        Vec3::new(67.600, 23.000, 2.400),
        Vec3::new(76.050, 23.000, 2.400),
        Vec3::new(84.500, 23.000, 2.400),
        Vec3::new(92.950, 23.000, 2.400),
        Vec3::new(101.400, 23.000, 2.400),
        Vec3::new(109.850, 23.000, 2.400),
        Vec3::new(118.300, 23.000, 2.400),
        Vec3::new(126.750, 23.000, 2.400),
        Vec3::new(135.200, 23.000, 2.400),
        Vec3::new(143.650, 23.000, 2.400),
        Vec3::new(152.100, 23.000, 4.822),
        Vec3::new(156.325, 23.000, 6.965),
        Vec3::new(160.550, 23.000, 9.046),
        Vec3::new(164.775, 23.000, 11.026),
    ];
    let style = PathBuf::from("src/test_files/style.css");
    let mesh = sal_3dlib::trimesh::load(&PathBuf::from(format!("src/test_files/FORTUNA.stl")), 1000.0).unwrap();
    init_table_buttocks(
        &mesh, 
        &buttocks, 
        &samples,
        &cheekbone_lines,
        &upper_deck_lines, 
        init_table_waterlines(
            &mesh,
            &waterlines,
            &samples,
            &cheekbone_lines,
            &upper_deck_lines,
            init_document(
                &style,
            ),
        )
    ).build()
    // init_document(
    //     &style,
    // ).build()
}
