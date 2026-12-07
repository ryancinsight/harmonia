"""Check the registry identities shared by a Harmonia consumer."""

import argparse
from pathlib import Path
import tomllib

REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
PROVIDERS = ("athena-core", "eunomia", "horae-time")
PACKAGE = "harmonia-coupling"


def registry_cohort(packages):
    cohort = {}
    for name in (PACKAGE, *PROVIDERS):
        matches = [package for package in packages if package["name"] == name]
        if len(matches) != 1:
            raise ValueError(f"{name} must resolve once; found {len(matches)} entries")
        (package,) = matches
        if package.get("source") != REGISTRY:
            raise ValueError(f"{name} must come from crates.io")
        cohort[name] = package

    dependencies = {entry.split()[0] for entry in cohort[PACKAGE].get("dependencies", [])}
    if missing := set(PROVIDERS) - dependencies:
        raise ValueError(f"{PACKAGE} is missing provider edges: {', '.join(sorted(missing))}")
    return cohort


def verify_duplicate_athena_core_is_rejected(packages, athena_core):
    duplicate = dict(athena_core, version="0.99.999")
    try:
        registry_cohort([*packages, duplicate])
    except ValueError as error:
        if str(error) != "athena-core must resolve once; found 2 entries":
            raise
    else:
        raise ValueError("the planted second Athena Core version passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lockfile", type=Path)
    args = parser.parse_args()

    try:
        with args.lockfile.open("rb") as lockfile:
            packages = tomllib.load(lockfile)["package"]
        cohort = registry_cohort(packages)
        verify_duplicate_athena_core_is_rejected(packages, cohort["athena-core"])
    except (OSError, KeyError, ValueError) as error:
        raise SystemExit(f"{args.lockfile}: {error}") from error

    for name, package in cohort.items():
        print(f"{name} {package['version']} (crates.io)")
    print("Confirmed the guard rejects a planted second Athena Core version")


if __name__ == "__main__":
    main()
