use std::path::PathBuf;
use html_builder::{Document, colspan, rowspan, table, th, thead, tr};
use parry3d_f64::{math::Vec3, shape::TriMesh};

fn init_document(
    style_path: &PathBuf,
) -> Document {
    let translation = vec![
        ("Пантокерены", "Cross Curves")
    ].into_iter()
    .map(|(key, val)| (key.to_string(), val.to_string()));
    Document::new()
    // .localize(Translation::new(translation))
    .title("Плечи остойчивости формы")
    .style(std::fs::read_to_string(style_path).expect("Error to read `style.css` file"))
    .header(|header| header
        .class("main-header")
        .h1(|el| el
            .class("main-title")
            .text("Плечи остойчивости формы")
        )
    )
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
/// Находит осадку при которой V(heel, trim, draught) == volume.
/// Бисекция по draught.
fn find_draught_by_volume(mesh: &TriMesh, heel: f64, trim: f64, volume: &f64) -> f64 {
    let aabb = mesh.local_aabb();
    let height = aabb.maxs.z - aabb.mins.z;
    let mut min_z = aabb.mins.z - (height * 3.0);
    let mut max_z = aabb.maxs.z + (height * 3.0);

    loop {
        let curr_draught = (min_z + max_z) / 2.0;
        let (curr_volume, _) = sal_3dlib::calculate_hydrostatic(
            mesh,
            Vec3 { x: 0.0, y: 0.0, z: 0.0 },
            heel,
            trim,
            curr_draught,
        );
        if (curr_volume - volume).abs() < 0.1 {
            return curr_draught;
        }
        if curr_volume > *volume {
            max_z = curr_draught;
        } else {
            min_z = curr_draught;
        }
    }
}
/// Находит равновесный дифферент и осадку при заданных:
///   heel   — угол крена [град], фиксирован
///   volume — объемное водоизмещение, фиксировано (равнообъёмное наклонение)
///   xg     — продольная координата центра тяжести
///   model_x — координата центра вращения (мидель)
///
/// Условие равновесия по дифференту: xb(heel, trim, T) == xg
/// где T находится из условия V(heel, trim, T) == volume.
///
/// Возвращает (trim, draught, center_of_buoyancy).
fn find_equilibrium(
    mesh: &TriMesh,
    volume: f64,
    heel: f64,
    xg: f64,
    model_x: f64,
) -> (f64, f64, Vec3) {
    let mut min_trim = -30.0_f64;
    let mut max_trim =  30.0_f64;

    for _ in 0..80 {
        let trim = (min_trim + max_trim) / 2.0;

        // Шаг 1: найти осадку при которой объём == volume
        let draught = find_draught_by_volume(mesh, heel, trim, &volume);

        // Шаг 2: получить центр плавучести при этой посадке
        let (_, center) = sal_3dlib::calculate_hydrostatic(
            mesh,
            Vec3 { x: model_x, y: 0.0, z: 0.0 },
            heel,
            trim,
            draught,
        );

        // Шаг 3: невязка по продольной оси
        // delta_x > 0 → CB в носу относительно CG → нос надо поднять → trim уменьшить
        // delta_x < 0 → CB в корме относительно CG → нос надо опустить → trim увеличить
        let delta_x = center.x - xg;

        if delta_x.abs() < 1e-4 {
            return (trim, draught, center);
        }

        if delta_x > 0.0 {
            max_trim = trim;
        } else {
            min_trim = trim;
        }
    }

    // Вернуть лучшее приближение
    let trim = (min_trim + max_trim) / 2.0;
    let draught = find_draught_by_volume(mesh, heel, trim, &volume);
    let (_, center) = sal_3dlib::calculate_hydrostatic(
        mesh,
        Vec3 { x: model_x, y: 0.0, z: 0.0 },
        heel,
        trim,
        draught,
    );
    (trim, draught, center)
}

/// Находит xg при котором равновесный дифферент == target_trim (при heel == 0).
/// Нужен для определения продольного положения ЦТ
/// соответствующего заданному дифференту φi.
///
/// Бисекция по xg в пределах длины корпуса.
fn find_xg_for_target_trim(
    mesh: &TriMesh,
    volume: f64,
    target_trim: f64,
    model_x: f64,
) -> f64 {
    let aabb = mesh.local_aabb();
    let mut min_xg = aabb.mins.x;
    let mut max_xg = aabb.maxs.x;

    for _ in 0..60 {
        let xg = (min_xg + max_xg) / 2.0;

        // heel=0: ищем xg только по дифференту
        let (eq_trim, _, _) = find_equilibrium(mesh, volume, 0.0, xg, model_x);

        let delta = eq_trim - target_trim;

        if delta.abs() < 1e-3 {
            return xg;
        }

        // trim растёт при смещении xg в нос (+x)
        if delta < 0.0 {
            min_xg = xg;
        } else {
            max_xg = xg;
        }
    }

    (min_xg + max_xg) / 2.0
}

/// Плечо остойчивости формы при свободном дифференте.
///
/// Алгоритм:
///   1. По xg и heel находим равновесный trim и draught (find_equilibrium)
///   2. Из результата берём центр плавучести CB = (xb, yb, zb)
///   3. Считаем плечо: lv = yb * cos(heel) + zb * sin(heel)
///
/// Параметры:
///   volume  — объемное водоизмещение [м³] (постоянно, равнообъёмное наклонение)
///   heel    — угол крена θi [град]
///   xg      — продольная координата ЦТ, найденная из find_xg_for_target_trim
///   model_x — координата миделя
///
/// Возвращает (trim_eq, shoulder):
///   trim_eq  — равновесный дифферент [град]
///   shoulder — плечо остойчивости формы lv [м]
fn calc_shoulder_free_trim(
    mesh: &TriMesh,
    volume: f64,
    heel: f64,
    xg: f64,
    model_x: f64,
) -> (f64, f64) {
    let (trim_eq, _draught, center) = find_equilibrium(mesh, volume, heel, xg, model_x);

    let h_rad = heel.to_radians();

    // lv = TCB * cos(θ) + VCB * sin(θ)
    // TCB = center.y (поперечная координата ЦП)
    // VCB = center.z (вертикальная координата ЦП)
    let shoulder = center.y * h_rad.cos() + center.z * h_rad.sin();

    (trim_eq, shoulder)
}
fn init_table_2(
    mesh: &TriMesh,
    mut doc: Document,
    heel: Vec<f64>,
    trim: Vec<f64>,
    volumes: Vec<f64>,
    centeres: Vec<Vec3>,
) -> Document {
    let free_trim = centeres.len() > 1;
    for center_g in centeres.iter() {
        let model_x = center_g.x;
        doc = doc.section(|section| {
            section.class("section-1").el(table(), |table| {
                table.el(thead(), |thead| {
                    thead.el(tr(), |row| {
                        row.el(th(), |th| {
                            th.attr(colspan(), "12")
                                .text(format!(
                                    "Центр тяжести: xg={:.2} yg={:.2} zg={:.2}",
                                    center_g.x, center_g.y, center_g.z
                                ))
                        })
                    })
                })
            })
        });
        for t in trim.iter() {
            doc = doc
                .section(|section| {
                    section.class("section-2").el(table(), |table| {
                        table.el(thead(), |thead| {
                            thead.el(tr(), |first_row| {
                                first_row
                                    .el(th(), |th| {
                                        th.attr(colspan(), "5").text("Дифферент [град]")
                                    })
                                    .el(th(), |th| th.text(format!("{:.2}", t)))
                            })
                        })
                    })
                })
                .section(|section| {
                    section.class("section-3").el(table(), |table| {
                        let mut table = table.el(thead(), |thead| {
                            thead
                                .el(tr(), |first_row| {
                                    first_row
                                        .el(th(), |th| {
                                            th.class("bg-gray")
                                                .attr(rowspan(), "2")
                                                .raw("<i>V</i>")
                                                .text(" [м³]")
                                        })
                                        .el(th(), |th| {
                                            th.class("bg-gray")
                                                .attr(rowspan(), "2")
                                                .raw("Т")
                                                .text(" [м]")
                                        })
                                        .el(th(), |th| {
                                            th.class("bg-gray")
                                                .attr(colspan(), "10")
                                                .text("Угол крена [градус]")
                                        })
                                })
                                .el(tr(), |mut second_row| {
                                    for h in heel.iter() {
                                        second_row = second_row.el(th(), |th| {
                                            th.class("bg-gray").text(format!("{:.2}", h))
                                        });
                                    }
                                    second_row
                                })
                                .el(tr(), |mut third_row| {
                                    for i in 1..heel.len() + 3 {
                                        third_row = third_row.el(th(), |th| {
                                            th.class("bg-gray").text(format!("{:.2}", i))
                                        });
                                    }
                                    third_row
                                })
                        });
                        for volume in volumes.iter() {
                            let t0_draught = find_draught_by_volume(mesh, 0.0, *t, volume);
                            let xg = if free_trim {
                                find_xg_for_target_trim(mesh, *volume, *t, model_x)
                                // model_x
                            } else {
                                model_x
                            };
                            table = table.el(tr(), |mut row| {
                                row = row
                                    .el(th(), |th| th.text(format!("{:.2}", volume)))
                                    .el(th(), |th| th.text(format!("{:.2}", t0_draught)));
                                for h in heel.iter() {
                                    let shoulder = if free_trim {
                                        let (_trim_eq, s) = calc_shoulder_free_trim(
                                            mesh, *volume, *h, xg, model_x,
                                        );
                                        s
                                    } else {
                                        let draught =
                                            find_draught_by_volume(mesh, *h, *t, volume);
                                        let (_, cb) = sal_3dlib::calculate_hydrostatic(
                                            mesh,
                                            Vec3 { x: model_x, y: 0.0, z: 0.0 },
                                            *h,
                                            *t,
                                            draught,
                                        );
                                        let h_rad = h.to_radians();
                                        cb.y * h_rad.cos() - cb.z * h_rad.sin()
                                    };
                                    row = row
                                        .el(th(), |th| th.text(format!("{:.3}", shoulder)));
                                }
                                row
                            });
                        }
                        table
                    })
                });
        }
    }
    doc
}
pub(crate) fn eval() -> String {
    let trim = vec![0.0];
    let heel = vec![0.0, 5.0, 10.0, 15.0, 20.0, 25.0];
    let volumes = (1..25).map(|i| i as f64 * 250.0).collect();
    let style = PathBuf::from("src\\test_files\\style.css");
    let mesh = sal_3dlib::trimesh::load(
        &PathBuf::from("src\\test_files\\Hull_clean.stl"),
        1.0,
    ).unwrap();
    let centeres = vec![
        Vec3 { x: 60.0, y: 0.0, z: 0.0 },
        Vec3 { x: 60.0, y: 0.0, z: 4.0 },
    ];

    init_table_2(&mesh, init_document(&style), heel, trim, volumes, centeres).build()
}
