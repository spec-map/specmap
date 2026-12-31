mod golden;
mod golden_cases;
pub mod mutations;
pub mod recall;

pub use golden::{failures_of, golden_failures, golden_failures_with, selected_specs};

pub struct GoldenCase {
    pub name: String,
    pub change: Vec<(String, String)>,
    pub must: Vec<String>,
    pub must_not: Vec<String>,
    pub full: bool,
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

pub fn golden_case(
    name: &str,
    change: &[(&str, &str)],
    must: &[&str],
    must_not: &[&str],
    full: bool,
) -> GoldenCase {
    GoldenCase {
        name: name.to_string(),
        change: change
            .iter()
            .map(|(file, text)| (file.to_string(), text.to_string()))
            .collect(),
        must: strings(must),
        must_not: strings(must_not),
        full,
    }
}

pub fn golden_cases() -> Vec<GoldenCase> {
    let stubbed = golden_cases::stubbed_styles().iter().map(|(file, style)| {
        golden_case(
            &format!("a class a spec only stubs selects that spec: {style}"),
            &[(&format!("lib/stub_targets/{file}.rb"), "\n# change\n")],
            &[
                "spec/lib/stub_targets/loader_spec.rb",
                "spec/lib/stub_targets/mocks_spec.rb",
            ],
            &["spec/models/shelf_spec.rb", "spec/lib/csv_exporter_spec.rb"],
            false,
        )
    });
    stubbed.chain(golden_cases::cases()).collect()
}
