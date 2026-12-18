#!/usr/bin/env bash
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
name="$1"
case "$name" in
    anchor) revision=07e449cfee635c7a7c489978493faf1e3925b4e3 ;;
    lifeline) revision=ffa214a47a39e0def0866e36187b03c6e2be97c6 ;;
    covenant) revision=669b1c21d02d5c06909f773a09cd67323340ef93 ;;
    bastion) revision=ca5ac5a7d51206d9829813a976f3773cf8f80465 ;;
    envoy) revision=294580f3f5ae4da939c191fd5444b42c5b72814d ;;
    tribunal) revision=fdeca3cc9f595ccdd0583c666d8971561478f024 ;;
    *) echo "Unknown TAXLANE workbench: $name" >&2; exit 1 ;;
esac

tree="$(git rev-parse "HEAD:projects/$name")"
owner_revision="$(git rev-parse HEAD)"
original_tree="$(git rev-parse "$revision^{tree}")"
if [[ "$tree" != "$original_tree" ]]; then
    # Accept only the reviewed host integration and launcher changes.
    case "$name" in
        anchor) expected=$'M\t.roles/assurance/cohort-distribution-disability-rights-appeals.md\nM\t.roles/assurance/privacy-identity-minimization.md\nM\t.roles/editorial/citation-auditor.md\nM\t.roles/editorial/numeracy-checker.md\nM\t.roles/editorial/scope-keeper.md\nM\t.roles/panel-reviewer/panel.md\nM\t.roles/parliament/aging-adequacy-advocate.md\nM\t.roles/parliament/benefits-operations.md\nM\t.roles/parliament/disability-policy-access.md\nM\t.roles/parliament/labor-employer-economist.md\nM\t.roles/parliament/payment-integrity-due-process.md\nM\t.roles/parliament/public-finance-solvency.md\nM\t.roles/parliament/retirement-system-actuary.md\nM\t.roles/stakeholders/disabled-claimant.md\nM\t.roles/stakeholders/employer-payroll.md\nM\t.roles/stakeholders/frontline-benefits-worker.md\nM\t.roles/stakeholders/future-beneficiary-taxpayer.md\nM\t.roles/stakeholders/retiree.md\nM\t.roles/stakeholders/worker-caregiver.md\nA\tdocs/vtrace/REVIEW.md\nA\tdocs/vtrace/TRACE.md' ;;
        bastion) expected=$'A\tdocs/vtrace/REVIEW.md\nA\tdocs/vtrace/TRACE.md' ;;
        tribunal) expected=$'A\tdocs/vtrace/PROFILE\nA\tdocs/vtrace/README.md\nA\ttests/browser/launcher-readiness.spec.js\nM\tweb/app.js' ;;
        *) expected=$'A\tdocs/vtrace/PROFILE\nA\tdocs/vtrace/README.md' ;;
    esac
    case "$name" in
        bastion)
            role_changes=''
            role_changes+=$'M\t.roles/assurance/civilian-control-law-safety-readiness.md\n'
            role_changes+=$'M\t.roles/assurance/classification-operational-security.md\n'
            role_changes+=$'M\t.roles/editorial/citation-auditor.md\n'
            role_changes+=$'M\t.roles/editorial/numeracy-checker.md\n'
            role_changes+=$'M\t.roles/editorial/scope-keeper.md\n'
            role_changes+=$'M\t.roles/panel-reviewer/panel.md\n'
            role_changes+=$'M\t.roles/parliament/acquisition-industrial-base.md\n'
            role_changes+=$'M\t.roles/parliament/alliance-interoperability.md\n'
            role_changes+=$'M\t.roles/parliament/civilian-strategy-force-planner.md\n'
            role_changes+=$'M\t.roles/parliament/defense-comptroller.md\n'
            role_changes+=$'M\t.roles/parliament/independent-test-oversight.md\n'
            role_changes+=$'M\t.roles/parliament/logistics-sustainment.md\n'
            role_changes+=$'M\t.roles/parliament/operational-readiness.md\n'
            role_changes+=$'M\t.roles/parliament/service-member-family.md\n'
            role_changes+=$'M\t.roles/stakeholders/ally-partner.md\n'
            role_changes+=$'M\t.roles/stakeholders/depot-logistics-workforce.md\n'
            role_changes+=$'M\t.roles/stakeholders/installation-community.md\n'
            role_changes+=$'M\t.roles/stakeholders/mission-user.md\n'
            role_changes+=$'M\t.roles/stakeholders/prime-small-supplier.md\n'
            role_changes+=$'M\t.roles/stakeholders/service-member-family.md\n'
            role_changes+=$'M\t.roles/stakeholders/taxpayer-oversight.md\n'
            expected="$role_changes$expected"
            ;;
        covenant)
            role_changes=''
            role_changes+=$'M\t.roles/assurance/clinical-rights-continuity.md\n'
            role_changes+=$'M\t.roles/assurance/health-identity-privacy.md\n'
            role_changes+=$'M\t.roles/editorial/citation-auditor.md\n'
            role_changes+=$'M\t.roles/editorial/numeracy-checker.md\n'
            role_changes+=$'M\t.roles/editorial/scope-keeper.md\n'
            role_changes+=$'M\t.roles/panel/disability-law-practitioner.md\n'
            role_changes+=$'M\t.roles/panel/health-services-researcher.md\n'
            role_changes+=$'M\t.roles/panel/rural-health-operator.md\n'
            role_changes+=$'M\t.roles/panel/veteran-transition-practitioner.md\n'
            role_changes+=$'M\t.roles/panel/veterans-policy-methodologist.md\n'
            role_changes+=$'M\t.roles/parliament/claims-appeals-adjudicator.md\n'
            role_changes+=$'M\t.roles/parliament/delivery-procurement-capacity-realist.md\n'
            role_changes+=$'M\t.roles/parliament/military-civilian-transition-lead.md\n'
            role_changes+=$'M\t.roles/parliament/veteran-care-clinician.md\n'
            role_changes+=$'M\t.roles/parliament/veteran-rural-access-advocate.md\n'
            role_changes+=$'M\t.roles/parliament/veterans-health-disability-economist.md\n'
            role_changes+=$'M\t.roles/parliament/veterans-system-planner.md\n'
            role_changes+=$'M\t.roles/stakeholder/claims-worker.md\n'
            role_changes+=$'M\t.roles/stakeholder/disabled-veteran.md\n'
            role_changes+=$'M\t.roles/stakeholder/employer-community-provider.md\n'
            role_changes+=$'M\t.roles/stakeholder/family-caregiver.md\n'
            role_changes+=$'M\t.roles/stakeholder/frontline-clinician.md\n'
            role_changes+=$'M\t.roles/stakeholder/rural-veteran.md\n'
            role_changes+=$'M\t.roles/stakeholder/veteran.md\n'
            expected="$role_changes$expected"
            ;;
        envoy)
            role_changes=''
            role_changes+=$'M\t.roles/assurance/do-no-harm-human-rights.md\n'
            role_changes+=$'M\t.roles/assurance/security-source-protection.md\n'
            role_changes+=$'M\t.roles/editorial/citation-auditor.md\n'
            role_changes+=$'M\t.roles/editorial/numeracy-checker.md\n'
            role_changes+=$'M\t.roles/editorial/scope-keeper.md\n'
            role_changes+=$'M\t.roles/panel/foreign-assistance-methodologist.md\n'
            role_changes+=$'M\t.roles/panel/humanitarian-evaluation-practitioner.md\n'
            role_changes+=$'M\t.roles/panel/international-law-practitioner.md\n'
            role_changes+=$'M\t.roles/panel/localization-researcher.md\n'
            role_changes+=$'M\t.roles/panel/public-finance-auditor.md\n'
            role_changes+=$'M\t.roles/parliament/career-diplomat.md\n'
            role_changes+=$'M\t.roles/parliament/crisis-logistics-response-officer.md\n'
            role_changes+=$'M\t.roles/parliament/development-humanitarian-practitioner.md\n'
            role_changes+=$'M\t.roles/parliament/international-economist.md\n'
            role_changes+=$'M\t.roles/parliament/regional-local-partner-representative.md\n'
            role_changes+=$'M\t.roles/parliament/security-assistance-oversight-lead.md\n'
            role_changes+=$'M\t.roles/parliament/treaty-law-human-rights-counsel.md\n'
            role_changes+=$'M\t.roles/stakeholder/affected-local-community.md\n'
            role_changes+=$'M\t.roles/stakeholder/ally-multilateral-institution.md\n'
            role_changes+=$'M\t.roles/stakeholder/diplomatic-workforce.md\n'
            role_changes+=$'M\t.roles/stakeholder/humanitarian-responder.md\n'
            role_changes+=$'M\t.roles/stakeholder/local-civil-society.md\n'
            role_changes+=$'M\t.roles/stakeholder/partner-government.md\n'
            role_changes+=$'M\t.roles/stakeholder/taxpayer-oversight-body.md\n'
            expected="$role_changes$expected"
            ;;
        lifeline)
            role_changes=''
            role_changes+=$'M\t.roles/assurance/adequacy-rights-protection.md\n'
            role_changes+=$'M\t.roles/assurance/privacy-identity-minimization.md\n'
            role_changes+=$'M\t.roles/editorial/citation-auditor.md\n'
            role_changes+=$'M\t.roles/editorial/numeracy-checker.md\n'
            role_changes+=$'M\t.roles/editorial/scope-keeper.md\n'
            role_changes+=$'M\t.roles/panel/labor-economics-reviewer.md\n'
            role_changes+=$'M\t.roles/panel/legal-aid-practitioner.md\n'
            role_changes+=$'M\t.roles/panel/public-administration-scholar.md\n'
            role_changes+=$'M\t.roles/panel/social-policy-methodologist.md\n'
            role_changes+=$'M\t.roles/panel/state-benefits-director.md\n'
            role_changes+=$'M\t.roles/parliament/child-family-advocate.md\n'
            role_changes+=$'M\t.roles/parliament/frontline-benefits-administrator.md\n'
            role_changes+=$'M\t.roles/parliament/household-economist.md\n'
            role_changes+=$'M\t.roles/parliament/income-security-system-planner.md\n'
            role_changes+=$'M\t.roles/parliament/labor-work-incentive-economist.md\n'
            role_changes+=$'M\t.roles/parliament/payment-integrity-due-process-lead.md\n'
            role_changes+=$'M\t.roles/parliament/state-local-delivery-realist.md\n'
            role_changes+=$'M\t.roles/stakeholder/applicant-recipient-household.md\n'
            role_changes+=$'M\t.roles/stakeholder/child-dependent.md\n'
            role_changes+=$'M\t.roles/stakeholder/community-provider.md\n'
            role_changes+=$'M\t.roles/stakeholder/employer.md\n'
            role_changes+=$'M\t.roles/stakeholder/frontline-caseworker.md\n'
            role_changes+=$'M\t.roles/stakeholder/state-local-administrator.md\n'
            role_changes+=$'M\t.roles/stakeholder/taxpayer.md\n'
            expected="$role_changes$expected"
            ;;
        tribunal)
            role_changes=''
            role_changes+=$'M\t.roles/assurance/constitutional-rights-independence.md\n'
            role_changes+=$'M\t.roles/assurance/privacy-evidence-bias-contestability.md\n'
            role_changes+=$'M\t.roles/editorial/citation-auditor.md\n'
            role_changes+=$'M\t.roles/editorial/numeracy-checker.md\n'
            role_changes+=$'M\t.roles/editorial/scope-keeper.md\n'
            role_changes+=$'M\t.roles/panel/constitutional-law-practitioner.md\n'
            role_changes+=$'M\t.roles/panel/court-administration-scholar.md\n'
            role_changes+=$'M\t.roles/panel/criminology-methodologist.md\n'
            role_changes+=$'M\t.roles/panel/reentry-program-operator.md\n'
            role_changes+=$'M\t.roles/panel/victim-services-practitioner.md\n'
            role_changes+=$'M\t.roles/parliament/civil-rights-community-trust-advocate.md\n'
            role_changes+=$'M\t.roles/parliament/corrections-reintegration-practitioner.md\n'
            role_changes+=$'M\t.roles/parliament/judge-due-process-steward.md\n'
            role_changes+=$'M\t.roles/parliament/justice-operations-finance-analyst.md\n'
            role_changes+=$'M\t.roles/parliament/justice-system-planner.md\n'
            role_changes+=$'M\t.roles/parliament/prosecutor-public-safety-lead.md\n'
            role_changes+=$'M\t.roles/parliament/public-defender-legal-aid-advocate.md\n'
            role_changes+=$'M\t.roles/parliament/victim-services-advocate.md\n'
            role_changes+=$'M\t.roles/stakeholder/accused-detained-person.md\n'
            role_changes+=$'M\t.roles/stakeholder/community-taxpayer.md\n'
            role_changes+=$'M\t.roles/stakeholder/correctional-reentry-worker.md\n'
            role_changes+=$'M\t.roles/stakeholder/family.md\n'
            role_changes+=$'M\t.roles/stakeholder/frontline-court-worker.md\n'
            role_changes+=$'M\t.roles/stakeholder/law-enforcement-emergency-responder.md\n'
            role_changes+=$'M\t.roles/stakeholder/victim-survivor.md\n'
            expected="$role_changes$expected"
            ;;
    esac
    expected="$(printf '%s\n%s\n' "$expected" $'A\tbick-roles.json' |
        LC_ALL=C sort -t $'\t' -k2,2)"
    changes="$(git diff --no-renames --name-status "$original_tree" "$tree")"
    if [[ "$changes" != "$expected" ]]; then
        printf 'Unexpected source changes for %s:\n%s\n' "$name" "$changes" >&2
        exit 1
    fi

    date="$(git show -s --format=%cI "$owner_revision")"
    revision="$(printf '%s source from TAXLANE revision %s\n' "${name^^}" "$owner_revision" |
        GIT_AUTHOR_NAME='TAXLANE Pages' GIT_COMMITTER_NAME='TAXLANE Pages' \
        GIT_AUTHOR_EMAIL='taxlane-pages@example.invalid' GIT_COMMITTER_EMAIL='taxlane-pages@example.invalid' \
        GIT_AUTHOR_DATE="$date" GIT_COMMITTER_DATE="$date" \
        git commit-tree "$tree" -p "$revision")"
fi
test "$(git rev-parse "$revision^{tree}")" = "$tree"
source_dir="${RUNNER_TEMP:?}/$name-source"
git worktree add --detach "$source_dir" "$revision"
cd "$source_dir"

install_bindings() {
    local directory="$RUNNER_TEMP/$name-bindgen"
    mkdir -p "$directory"
    curl --fail --location --retry 2 --max-time 60 https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.127/wasm-bindgen-0.2.127-x86_64-unknown-linux-musl.tar.gz -o "$directory/bindgen.tar.gz"
    echo "61d4a7dc85acfa0d2354ccc0b8361928c7e52a746d17f28ebaa795ed3dc1614a  $directory/bindgen.tar.gz" | sha256sum --check
    tar -xzf "$directory/bindgen.tar.gz" -C "$directory" --strip-components=1
    export PATH="$directory:$PATH"
}

case "$name" in
    anchor)
        export RUSTUP_TOOLCHAIN=1.95.0 CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2
        export SOURCE_SHA="$revision" CARGO_HOME="$RUNNER_TEMP/$name-cargo-home" CARGO_TARGET_DIR="$RUNNER_TEMP/$name-target"
        rustup toolchain install 1.95.0 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
        install_bindings
        python -m unittest discover -s tools -p 'test_*.py' -v
        python tools/build-pages.py --inputs "${RUNNER_TEMP}/anchor-inputs" --cargo-home "${CARGO_HOME}" --target "${CARGO_TARGET_DIR}" --source-output "${RUNNER_TEMP}/anchor-private-source-artifacts"
        python tools/check-native.py --inputs "${RUNNER_TEMP}/anchor-inputs" --cargo-home "${CARGO_HOME}" --target "${CARGO_TARGET_DIR}" --output "${RUNNER_TEMP}/anchor-native-controls" --expected-commit "${SOURCE_SHA}"
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        npm test
        python tools/check-controls.py --site dist/ANCHOR --output "${RUNNER_TEMP}/anchor-response-controls" --inputs "${RUNNER_TEMP}/anchor-inputs" --cargo-home "${CARGO_HOME}" --target "${CARGO_TARGET_DIR}" --expected-commit "${SOURCE_SHA}"
        python tools/check-worker-local.py --site dist/ANCHOR --matrix "${RUNNER_TEMP}/anchor-response-controls" --output "${RUNNER_TEMP}/anchor-worker-controls" --expected-commit "${SOURCE_SHA}"
        python tools/check-source-replay.py --site dist/ANCHOR --artifacts "${RUNNER_TEMP}/anchor-private-source-artifacts" --output "${RUNNER_TEMP}/anchor-source-replay" --expected-commit "${SOURCE_SHA}" --browser
        ;;
    lifeline)
        export RUSTUP_TOOLCHAIN=1.95.0 CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2
        export SOURCE_SHA="$revision" CARGO_HOME="$RUNNER_TEMP/$name-cargo-home" CARGO_TARGET_DIR="$RUNNER_TEMP/$name-target"
        rustup toolchain install 1.95.0 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
        python -m unittest discover -s tools -p 'test_*.py' -v
        python tools/build-pages.py --inputs "${RUNNER_TEMP}/lifeline-inputs" --cargo-home "${CARGO_HOME}" --target "${CARGO_TARGET_DIR}" --source-output "${RUNNER_TEMP}/lifeline-private-source-artifacts"
        cargo fmt --all --check
        rustup run 1.95.0 rustfmt --check tools/native-control.rs
        cargo test --offline --locked --workspace --all-targets
        cargo clippy --offline --locked --workspace --all-targets -- -D warnings
        cargo clippy --offline --locked --lib --target wasm32-unknown-unknown -- -D warnings
        cargo run --offline --locked --quiet --bin lifeline -- analyze fixtures/cedar-benefit-path.tsv
        cargo run --offline --locked --quiet --bin lifeline -- official-baseline fixtures/official/usda-fns-snap-2024-2025.tsv
        cargo run --offline --locked --quiet --bin lifeline -- observation-readiness fixtures/official/calfresh-postimplementation-observation-readiness-2026-07-31.tsv
        cargo run --offline --locked --quiet --bin lifeline -- program-held-pack fixtures/synthetic/calfresh-semantic-program.tsv
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        npm test
        python tools/check-controls.py --site dist/LIFELINE --output "${RUNNER_TEMP}/lifeline-response-controls" --inputs "${RUNNER_TEMP}/lifeline-inputs" --cargo-home "${CARGO_HOME}" --target "${CARGO_TARGET_DIR}" --expected-commit "${SOURCE_SHA}"
        python tools/check-worker-local.py --site dist/LIFELINE --controls "${RUNNER_TEMP}/lifeline-response-controls/controls.jsonl" --native "${RUNNER_TEMP}/lifeline-response-controls/native.jsonl" --output "${RUNNER_TEMP}/lifeline-worker-controls" --expected-commit "${SOURCE_SHA}"
        python tools/check-source-replay.py --site dist/LIFELINE --artifacts "${RUNNER_TEMP}/lifeline-private-source-artifacts" --output "${RUNNER_TEMP}/lifeline-source-replay" --expected-commit "${SOURCE_SHA}" --browser
        ;;
    covenant)
        rustup show
        cargo fmt --all --check
        cargo check --locked --workspace --all-targets
        cargo test --locked --workspace --all-targets
        cargo clippy --locked --workspace --all-targets -- -D warnings
        cargo run --locked --quiet -- analyze fixtures/cedar-veteran-continuity.tsv
        python -m pip install --require-hashes --only-binary=:all: -r tools/requirements-source.txt
        cargo clippy --locked --lib --target wasm32-unknown-unknown -- -D warnings
        python tools/build-pages.py
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        npm test
        ;;
    bastion)
        export RUSTUP_TOOLCHAIN=1.95.0 CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2
        export SOURCE_SHA="$revision" CARGO_HOME="$RUNNER_TEMP/$name-cargo-home" CARGO_TARGET_DIR="$RUNNER_TEMP/$name-target"
        rustup toolchain install 1.95.0 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
        install_bindings
        python -m unittest discover -s tools -p 'test_*.py' -v
        python tools/build-pages.py --inputs "${RUNNER_TEMP}/bastion-inputs" --cargo-home "${CARGO_HOME}" --target "${CARGO_TARGET_DIR}" --source-output "${RUNNER_TEMP}/bastion-private-source-artifacts"
        python tools/check-native.py --inputs "${RUNNER_TEMP}/bastion-inputs" --cargo-home "${CARGO_HOME}" --target "${CARGO_TARGET_DIR}" --output "${RUNNER_TEMP}/bastion-native-controls" --expected-commit "${SOURCE_SHA}"
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        npm test
        python tools/check-controls.py --site dist/BASTION --output "${RUNNER_TEMP}/bastion-response-controls" --inputs "${RUNNER_TEMP}/bastion-inputs" --cargo-home "${CARGO_HOME}" --target "${CARGO_TARGET_DIR}" --expected-commit "${SOURCE_SHA}"
        python tools/check-worker-local.py --site dist/BASTION --matrix "${RUNNER_TEMP}/bastion-response-controls" --output "${RUNNER_TEMP}/bastion-worker-controls" --expected-commit "${SOURCE_SHA}"
        python tools/check-source-replay.py --site dist/BASTION --artifacts "${RUNNER_TEMP}/bastion-private-source-artifacts" --output "${RUNNER_TEMP}/bastion-source-replay" --expected-commit "${SOURCE_SHA}" --browser
        ;;
    envoy)
        rustup show
        python tools/verify-regional-source.py
        cargo fmt --all --check
        cargo check --locked --workspace --all-targets
        cargo test --locked --workspace --all-targets
        cargo clippy --locked --workspace --all-targets -- -D warnings
        cargo run --locked --quiet -- analyze fixtures/cedar-assistance-realization.tsv
        cargo run --locked --quiet -- official-baseline fixtures/official/foreignassistance-fy2024-regions.tsv
        cargo clippy --locked --lib --target wasm32-unknown-unknown -- -D warnings
        python tools/build-pages.py
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        npm test
        ;;
    tribunal)
        rustup show
        cargo fmt --all --check
        cargo check --locked --workspace --all-targets
        cargo test --locked --workspace --all-targets
        cargo clippy --locked --workspace --all-targets -- -D warnings
        cargo run --locked --quiet -- analyze fixtures/cedar-caseflow.tsv
        cargo clippy --locked --lib --target wasm32-unknown-unknown -- -D warnings
        python tools/build-pages.py
        npm ci --fetch-retries=1 --fetch-timeout=60000
        npx playwright install chromium
        npm test
        ;;
esac

# The original source-replay checks verify the public runtime allowlist.
# Restrict publication to that site. Full source artifacts remain on the runner.
mkdir -p "$root/target/fiscal-pages/$name"
cp -a "dist/${name^^}/." "$root/target/fiscal-pages/$name/"
python "$root/tools/write-fiscal-runtime-receipt.py" \
    "$root/target/fiscal-pages/$name" "$root/target/fiscal-pages/$name-runtime.json" \
    "$owner_revision" "$tree" "$revision"
