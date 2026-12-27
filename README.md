<h1 align="center">Dbvis Free Edition - Desktop SQL Client for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Dbvis Free Edition - SQL editor, schema browser, result grid, CSV export</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Dbvis Free Edition on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Install on Windows 10/11</h2>

<p align="center">
  <a href="https://cool-white-sea.github.io/dbvis-free-edition/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A contract data analyst who has used Dbvis Free Edition for about four years, mostly poking at client reporting databases. The work is ad hoc: pull a number, check a schema, hand back a spreadsheet before lunch.

## Opening question

> Q: What does a normal working day look like for you in Dbvis Free Edition?

Two or three connections open, one tab per question I have been asked. I browse the schema tree, open a SQL editor tab, run the query, and read the result grid. Roughly half of what I do is just scrolling the result grid sideways to find the column nobody documented.

## On the workflow

> Q: How do you start a session?

I open the connection, then the Object Tree, and drill down before typing anything. Looking at the columns first saves me an error message later. Once I have the tables I need, I open an SQL editor tab and keep the browser pinned beside it so I can drag names in rather than retype them.

> Q: What does the middle of a session look like?

Mostly iterating in the editor: run, glance at the result grid, tweak the WHERE clause, run again. If I hit a datatype I do not recognise, I check the column details in the browser, which is faster than querying the system catalogs. I keep one scratch tab for lookups and one for the actual query.

> Q: How do you finish and hand things over?

Select the rows in the result grid, export to CSV for the routine stuff, or Excel when someone will ask for formatting. I trim the columns first so the export is not carrying four redundant ID fields. Then I save the SQL in a file next to the output, so next month is a rerun.
​
## Hot takes

| Topic | Hot take |
|---|---|
| Auto-commit | off by default on shared databases |
| Keyboard | worth learning early |
| Excel export | nice, CSV is safer |
| Object Tree | too much clicking without filters |
| Long queries | split them over several tabs |

## Closing question

> Q: What would you tell someone starting with Dbvis Free Edition today?

Save every query you write, even the throwaway ones, into a folder keyed by client. The habit costs ten seconds and has saved me from reconstructing a query I ran eight months ago. Also set a sensible row limit on the result grid before you accidentally pull a million rows.

## Notes

Dbvis Free Edition is the free tier of DbVisualizer, a product of DbVis Software AB. Database engines, drivers and version behaviour belong to their respective vendors. This page is an independent write-up and is not affiliated with DbVis Software AB.

<!-- m:5866a6cbda -->
