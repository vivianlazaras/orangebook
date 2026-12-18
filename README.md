> **Disclaimer:** This code and any derivative works are not medical advice and should not be used in place of a licensed clinician or to make clinical, dosing, or treatment decisions. This repository is an analytical and data-linkage project intended to illustrate structured relationships across public biomedical datasets and support research fluency.

# FDA Orange Book + PubChem Visualizer

A lightweight data-linkage project that cross-references the **FDA Orange Book** (approved/licensed pharmaceutical products) with **NIH PubChem** records to map bioassays associated with drug ingredients.

## Purpose

This project makes it easier to explore how U.S.-approved drugs connect to underlying assay records and to demonstrate the value of structured data relationships in biomedical research. It grew out of an interest in making public health and pharmacology data slightly less opaque to inspect, and originally motivated [`wrappedviz`](https://crates.io/crates/wrappedviz) for exploring the resulting graph.

## Repository Structure

1. **`sql/orangebook.sql`** — Primary PostgreSQL schema for storing Orange Book entries and linked PubChem metadata.
2. **Parser (Rust crate)** — Parses tilde-delimited (`~`) Orange Book extracts into PostgreSQL and links records to PubChem entries by ingredient name where matches exist.

## Status & Caveats

* Recovered local snapshot being pushed to GitHub; run instructions, pinned dataset snapshots, and schema/join caveats (such as salt forms, combination products, and unlinked entries) are still being documented.
* Counts derived from this pipeline (such as entries matching fentanyl or assays tagged with human-subject metadata) reflect the parser's matching rules and snapshot date, not clinical conclusions.