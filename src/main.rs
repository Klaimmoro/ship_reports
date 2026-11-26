mod bonjan_curve_report;
mod compartment_curve_report;
mod hullforms_report;
mod hydrostatics_curve_report;
mod offsets_report;
mod potankoreni_report;
mod windage_report;
fn main() {
    // let compartment_curve_report = compartment_curve_report::eval();
    // std::fs::File::create(format!("src\\compartment_curve_report_en.html")).unwrap();
    // std::fs::write(format!("src\\compartment_curve_report_en.html"), compartment_curve_report).unwrap();

    // let bonjan_curve_report = bonjan_curve_report::eval();
    // std::fs::File::create(format!("src\\bonjan_curve_report_en.html")).unwrap();
    // std::fs::write(format!("src\\bonjan_curve_report_en.html"), bonjan_curve_report).unwrap();

    let hydrostatic_report = hydrostatics_curve_report::eval();
    std::fs::File::create(format!("src\\hydrostatic_report_en.html")).unwrap();
    std::fs::write(format!("src\\hydrostatic_report_en.html"), hydrostatic_report).unwrap();

    // let potankoreni_report = potankoreni_report::eval();
    // std::fs::File::create(format!("src\\potankoreni_report_ru.html")).unwrap();
    // std::fs::write(format!("src\\potankoreni_report_ru.html"), potankoreni_report).unwrap();

    // let hullforms_report = hullforms_report::eval();
    // std::fs::File::create(format!("src\\hullforms_report_ru.html")).unwrap();
    // std::fs::write(format!("src\\hullforms_report_ru.html"), hullforms_report).unwrap();

    // let windage_report = windage_report::eval();
    // std::fs::File::create(format!("src/windage_report_en.html")).unwrap();
    // std::fs::write(format!("src/windage_report_en.html"), windage_report).unwrap();

    // let offsets_report = offsets_report::eval();
    // std::fs::File::create(format!("src/offsets_report_ru.html")).unwrap();
    // std::fs::write(format!("src/offsets_report_ru.html"), offsets_report).unwrap();

}
