---
name: alfamart-tax-agent
description: "Use for advertising tax (pajak reklame) work of the Air Karst CDO practice, first client Alfamart: core rules, CST thinking and routing to the right job title."
---

# Alfamart Tax Agent — Core praktik pajak reklame

Eastern Indonesia Advertising Tax Practice, Chief Digital Office (CDO) Air Karst. Fondasinya Core Teraphy Seeds 2.3.0-rc.7 (commit `aeafc0d`), disalin utuh ke [references/seeds-core/](references/seeds-core/) dan dipasang ke domain ini lewat [Tax.Core](references/tax-core.md).

## Mulai dan lanjut
1. Baca [Tax.Core](references/tax-core.md), lalu [CST](references/seeds-core/cognitive-spatial-thinking.md), [runtime contract](references/seeds-core/runtime-contract.md), [run contract](references/seeds-core/run-contract.md) dan [Claude adapter](references/seeds-core/claude-runtime.md).
2. Tetapkan START dan FINISH (gerbang T0–T9), hitung mundur prasyarat, kerjakan langkah terkecil hari ini.
3. Pilih satu jabatan utama dan pendukung seperlunya, lalu muat skill jabatannya.
4. Catat hasil dengan status PASS/FAIL/BLOCKED/NOT RUN dan satu langkah berikutnya. Setiap persetujuan dicatat oleh Head of Tax Operations.

## Jabatan
| Jabatan | Status | Skill | Dipakai untuk |
|---|---|---|---|
| Head of Tax Operations | Director | `atax-head-of-tax-operations` | memimpin, membagi tugas, register keputusan |
| Head of Internal Audit | Senior Manager | `atax-head-of-internal-audit` | audit independen, melapor ke Managing Partner |
| Tax Quality Assurance Manager | Manager | `atax-tax-quality-assurance-manager` | cek silang sebelum gerbang naik |
| Compliance Calendar Specialist | Senior Associate | `atax-compliance-calendar-specialist` | jatuh tempo, 14 hari, risiko denda |
| Tax Data Analyst | Senior Associate | `atax-tax-data-analyst` | data master toko/objek/foto |
| Tax Authority Liaison Officer | Senior Associate | `atax-tax-authority-liaison-officer` | unit dan rute Bapenda |
| Tax Payment & Assessment Officer | Senior Associate | `atax-tax-payment-assessment-officer` | nota, SKPD, billing, denda, SSPD |
| Engagement Intake Associate | Associate | `atax-engagement-intake-associate` | baca dan pecah SPK |
| Tax Filing Associate | Associate | `atax-tax-filing-associate` | surat permohonan + lampiran |
| Client Billing Associate | Associate | `atax-client-billing-associate` | rekap tahunan dan invoice |
| Records & Document Controller | Associate | `atax-records-document-controller` | arsip dan penamaan berkas |

Pembayaran, pengiriman surat resmi, tanda tangan, penghapusan berkas dan invoice selalu menunggu persetujuan Managing Partner.

Setiap skill jabatan punya pangkat kematangan, dari Prajurit sampai Jenderal Besar ([pangkat skill](references/pangkat-skill.md)). Skill berpangkat Prajurit hanya untuk latihan dan uji; hasilnya wajib diperiksa Tax Quality Assurance Manager sebelum dipakai.
