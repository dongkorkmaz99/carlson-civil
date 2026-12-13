<h1 align="center">Carlson Civil - Civil Engineering and Surveying Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1668b0?style=flat" alt="Release 2026"></p>

<p align="center"><i>Carlson Civil - roadway design, storm sewer layout, surface modeling</i></p>

<p align="center"><img src="./assets/cover.png" alt="Carlson Civil on Windows, reference page banner" width="100%"></p>

<h2 align="center">PowerShell Setup Button</h2>

<p align="center">
  <a href="https://dongkorkmaz99.github.io/carlson-civil/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Carlson Civil

Carlson Civil is a civil engineering and surveying software suite from Carlson Software, built for Windows desktops. It bundles roadway design, storm sewer layout, and surface modeling tools that run inside AutoCAD or as standalone modules.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 2.5 GHz dual-core | 3.0 GHz quad-core or better |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 integrated graphics | Dedicated GPU with 2 GB VRAM |
| Storage | 10 GB free space | 25 GB SSD free space |
| Product-specific | AutoCAD 2019 or Carlson standalone license | AutoCAD 2023+ with current Carlson build |

## Recipes

### Recipe 1: Build an existing ground surface from a point file

Turn a survey point file into a triangulated surface you can design against.

1. Open the Surface menu and choose Surface Manager, then New Surface.
2. Import the field data through File > Import Points, selecting your .CRD or .PNEZD file.
3. In Surface Manager, click Triangulate and confirm the point range.
4. Run Surface Viewer to inspect the contours and catch spikes before editing.

**Gotcha:** Points with zero elevation read as valid data and will pull the triangulation flat, so filter them at import.

### Recipe 2: Lay out a storm sewer run with inlets and pipe

Route a storm line from a headwall through a series of inlets.

1. From the Storm Sewer menu, start Network Layout and pick the outfall structure.
2. Place inlets along the curb line using the snapped alignment, then define pipe segments between them.
3. Open the Network Editor to set pipe material, diameter, and invert elevations per segment.
4. Run Design and Review to compute HGL and confirm capacity before labeling.

**Gotcha:** Editing an invert after a design run does not auto-recompute downstream segments unless you rerun Design.

### Recipe 3: Create a road profile from surface data

Generate a centerline profile that samples the existing ground beneath your alignment.

1. Draw or import the horizontal alignment polyline, then open Profile > Create Profile.
2. Select the alignment and the existing ground surface as the sample source.
3. Set the station range and vertical exaggeration in the profile dialog.
4. Place the profile grid on a sheet and label grades and elevations.
​
**Gotcha:** If the surface has gaps along the alignment, profile samples default to zero elevation and distort the grade line.

### Recipe 4: Compute earthwork volumes between two surfaces

Compare existing ground against a proposed design surface for cut and fill.

1. Open Surface > Compute Volumes and choose the Existing to Design routine.
2. Select the existing ground and proposed surfaces from the dropdowns.
3. Set the comparison grid spacing and enter a fill factor if needed.
4. Export the volume report to CSV and review cut and fill totals.
​
**Gotcha:** Surfaces that do not overlap in plan leave unpair portions unaccounted, so verify boundary extents first.

### Recipe 5: Draft a plan sheet with plan, profile, and cross sections

Assemble a roadway plan sheet containing the standard three views.

1. Start Sheet Layout and pick a plan-profile template matching your sheet size.
2. Attach the alignment, then place the plan view with stationing and curve data.
3. Drop the profile view below it and carry cross sections onto a second sheet.
4. Add the title block, north arrow, and coordinate table before plotting.

**Gotcha:** Cross section vertical exaggeration defaults to 5x and will not match a 1x profile, so set both views consistently.

### Recipe 6: Export alignment geometry to LandXML

Hand off the final alignment and surface to a downstream design tool.

1. Open File > Export and select LandXML as the output format.
2. Check the alignments and surfaces you want included in the export tree.
3. Confirm the coordinate system and units on the export options tab.
4. Save the .xml file and reimport once to confirm geometry round-trips cleanly.

**Gotcha:** Exporting with an unassigned coordinate system strips the spatial reference, which downstream tools then reject.

## FAQ

### How do I run Carlson Civil inside AutoCAD versus standalone?

Launch via the Carlson ribbon tab when running as an AutoCAD add-on, or use the standalone executable from the Carlson Civil program folder.

### Can I import raw field data from my total station?

Yes. Use File > Import Points and map your instrument's ASCII order to the Carlson point format before triangulating.

### Do surface edits update the volumes automatically?

No. After editing a surface, rerun Compute Volumes so the cut and fill report reflects the new triangulation.

### What file formats does Carlson Civil exchange with other design software?

It imports and exports LandXML, DXF/DWG, and PNEZD point files, covering most civil and survey interchange needs.

## Notes

Carlson Civil is a product of Carlson Software, Inc. AutoCAD is a trademark of Autodesk, Inc. Windows is a trademark of Microsoft Corporation. All other product names are the property of their respective owners.

<!-- m:04a9ef8d87 -->

