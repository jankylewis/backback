use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[cfg(test)]
use bb_testkit::Outcome;
use bb_testkit::{Fqn, SpecList, SpecResult, Verdict};

#[derive(Clone, Debug, Default)]
pub(crate) struct TestModel {
    projects: BTreeMap<PathBuf, ProjectTests>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ProjectTests {
    pub(crate) specs: BTreeMap<Fqn, Option<SpecResult>>,
    pub(crate) expanded: bool,
    pub(crate) loading: bool,
    pub(crate) error: Option<String>,
    /// The assembly the last list read.
    pub(crate) assembly: Option<PathBuf>,
    /// Sources changed since that assembly was built (BB-BUG-105).
    pub(crate) stale: bool,
    /// When its Build began, while it builds (BB-FEAT-124).
    pub(crate) building: Option<std::time::Instant>,
}

impl TestModel {
    pub(crate) fn add_project(&mut self, path: PathBuf) {
        self.projects.entry(path).or_default();
    }

    pub(crate) fn projects(&self) -> &BTreeMap<PathBuf, ProjectTests> {
        &self.projects
    }

    pub(crate) fn project_mut(&mut self, path: &Path) -> Option<&mut ProjectTests> {
        self.projects.get_mut(path)
    }

    pub(crate) fn merge(&mut self, path: &Path, list: SpecList) {
        let project: &mut ProjectTests = self.projects.entry(path.to_path_buf()).or_default();
        let mut previous: BTreeMap<Fqn, Option<SpecResult>> = std::mem::take(&mut project.specs);
        project.assembly = Some(list.assembly);
        project.specs = list
            .specs
            .into_iter()
            .map(|fqn: Fqn| {
                let old: Option<SpecResult> = previous.remove(&fqn).flatten();
                (fqn, old)
            })
            .collect();
        project.loading = false;
        project.error = None;
    }

    /// Keep `result`; `false` when its project never listed it (a run
    /// from the source, BB-BUG-108): the caller lists the project, and the
    /// result stays for the list's merge.
    pub(crate) fn record(&mut self, path: &Path, result: SpecResult) -> bool {
        let project: &mut ProjectTests = self.projects.entry(path.to_path_buf()).or_default();
        let known: bool = project.assembly.is_some() && project.specs.contains_key(&result.fqn);
        project.specs.insert(result.fqn.clone(), Some(result));
        known
    }

    #[cfg(test)]
    pub(crate) fn outcome(&self, path: &Path, name: &str) -> Option<Outcome> {
        let fqn: Fqn = Fqn::new(name).ok()?;
        self.projects
            .get(path)?
            .specs
            .get(&fqn)?
            .as_ref()
            .map(|result: &SpecResult| result.outcome)
    }

    pub(crate) fn counts(&self, path: &Path) -> (usize, usize, usize, usize) {
        let mut counts: (usize, usize, usize, usize) = (0, 0, 0, 0);
        if let Some(project) = self.projects.get(path) {
            for result in project.specs.values() {
                match result.as_ref().map(|r: &SpecResult| r.outcome.verdict()) {
                    Some(Verdict::Pass) => counts.0 += 1,
                    Some(Verdict::Fail) => counts.1 += 1,
                    Some(Verdict::Skip) => counts.2 += 1,
                    None => counts.3 += 1,
                }
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn rediscovery_preserves_results_only_for_surviving_specs() {
        let mut model: TestModel = TestModel::default();
        let project: PathBuf = PathBuf::from("Fixture.csproj");
        model.merge(&project, listing(&["N.C.A", "N.C.B"]));
        model.record(&project, result("N.C.A", Outcome::Failed));
        model.merge(&project, listing(&["N.C.A", "N.C.C"]));
        assert_eq!(model.outcome(&project, "N.C.A"), Some(Outcome::Failed));
        assert_eq!(model.outcome(&project, "N.C.B"), None);
        assert_eq!(model.outcome(&project, "N.C.C"), None);
        assert_eq!(model.counts(&project), (0, 1, 0, 1));
    }

    /// BB-BUG-108: a test run by its source name before its project was
    /// listed keeps its result; the caller lists, and the list keeps it.
    #[test]
    fn a_result_of_an_unlisted_test_is_kept_and_asks_for_a_list() {
        let mut model: TestModel = TestModel::default();
        let project: PathBuf = PathBuf::from("Fixture.csproj");
        assert!(!model.record(&project, result("N.C.New", Outcome::Passed)));
        model.merge(&project, listing(&["N.C.A", "N.C.New"]));
        assert_eq!(model.outcome(&project, "N.C.New"), Some(Outcome::Passed));
        assert!(
            model.record(&project, result("N.C.A", Outcome::Failed)),
            "listed"
        );
    }

    fn listing(names: &[&str]) -> SpecList {
        SpecList {
            project: String::from("Fixture"),
            assembly: PathBuf::from("Fixture.dll"),
            specs: names
                .iter()
                .map(|name: &&str| Fqn::new(name).unwrap())
                .collect(),
            elapsed: Duration::ZERO,
        }
    }

    fn result(name: &str, outcome: Outcome) -> SpecResult {
        SpecResult {
            fqn: Fqn::new(name).unwrap(),
            outcome,
            duration: Duration::from_millis(8),
            message: None,
            stack: None,
        }
    }
}
