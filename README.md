<h1 align="center">Microsurvey CAD - Survey Drafting and COGO Tools on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3fb950?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Microsurvey CAD - survey drafting, COGO tools, contour generation, field data import</i></p>

<p align="center"><img src="./assets/cover.png" alt="Microsurvey CAD on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🪟 Open Install Guide</h2>

<p align="center">
  <a href="https://hongjohnson.github.io/microsurvey-cad/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Microsurvey CAD

MicroSurvey CAD is a Windows drafting and survey calculation package from MicroSurvey Software. It combines coordinate geometry, field data import, and contour generation in a single environment used by surveyors for boundary and topographic work.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 2.0 GHz dual-core | 3.0 GHz quad-core |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 1 GB VRAM | Discrete GPU, 2 GB VRAM |
| Storage | 5 GB free space | SSD with 10 GB free |
| Display | 1366 x 768 | 1920 x 1080 or higher |

## Recipes

### Recipe 1: Import a raw field file and reduce it to coordinates

Load a collector raw file so point coordinates land in the drawing.

1. Open **File > Import > Field Data** and pick the raw file from your collector.
2. Choose the matching format from the format list and confirm the coordinate order and units.
3. Set the point number range and any height of instrument offset.
4. Click **Import** and check the reduced points in the points manager before continuing.

**Gotcha:** A wrong coordinate order (north/east swapped) produces points in the wrong place, so verify one known point against a record before you draft.

### Recipe 2: Build a contour surface from a survey point cloud
​
Generate contour lines from a set of spot elevations.

1. Open **Survey > Contours > Create Contours** and select the point group to model.
2. Set the contour interval and name the surface file to store the triangulation.
3. Choose whether to clip the surface to a boundary polyline if you have one.
4. Generate and inspect the preview, then commit the contours to the drawing.

**Gotcha:** Stray or duplicate points create spikes in the triangulation, so run a point audit and remove outliers before building the surface.

### Recipe 3: Run an inverse between two points

Get bearing, distance, and slope between two known coordinates.

1. Open **Survey > COGO > Inverse**.
2. Pick the first point and the second point from the drawing or by number.
3. Read the bearing, horizontal distance, vertical difference, and grade in the results dialog.
4. Click **Annotate** to write the inverse label onto the drawing if you need a record.

**Gotcha:** The inverse uses the current drawing coordinate system, so a mismatched CRS between points will return a valid but incorrect bearing.

### Recipe 4: Compute and stake out a point from a baseline

Calculate offsets from a baseline and generate stakeout coordinates.

1. Open **Survey > COGO > Stakeout** and define the baseline by two points.
2. Enter the station and offset for the target, or pick an existing point to derive them.
3. Review the computed coordinates and the bearing/distance from the reference setup.
4. Export the stakepoints to a points file or send them to the selected instrument.

**Gotcha:** Station values are measured from the baseline start point, not the drawing origin, so re-check the baseline direction if results look mirrored.

### Recipe 5: Annotate and label reduced points in a drawing

Label points with number, elevation, and description for a deliverable.

1. Open **Points > Label Points** and select the point group.
2. Choose the label format (point number, elevation, description) from the label style list.
3. Set text height and the layer for annotations, then apply.
4. Adjust label placement by dragging any that overlap.

**Gotcha:** Very small text heights scale poorly at plot time, so size labels against the final plot scale, not the model view.

### Recipe 6: Export a drawing to DWG for a client

Hand off a survey drawing in a client-friendly CAD format.
​
1. Open **File > Export > DWG/DXF**.
2. Pick the DWG version the client uses and confirm the layer mapping.
3. Enable any needed attribute or xref handling.
4. Save and reopen the exported file to confirm layers and text came through.

**Gotcha:** Custom MicroSurvey objects that have no DWG equivalent may flatten to lines, so convert or explode them deliberately before export.

## FAQ

### Can Microsurvey CAD read raw files from common data collectors?

Yes. The field data import step supports a range of raw formats, and you map the coordinate order and units during import so collector output reduces correctly.

### Does Microsurvey CAD support coordinate systems and datum transformations?

It does. Drawing setup includes coordinate system selection, and COGO tools honor the active system, so transformations apply to computed and imported points.

### Can I generate contours from a LiDAR or point cloud import?

Contour generation works from point data inside the drawing, including imported point clouds reduced to points, and the surface is stored in a file you can reuse.

### How do I move a drawing to another computer without losing point data?
​
Export the points to a points file and keep the drawing's point database together, or use the project file so the point list and drawing stay linked when moved.

## Notes

MicroSurvey CAD is a commercial product of MicroSurvey Software Inc. Windows, DWG, and DXF are trademarks or formats of their respective owners. Feature names and menu paths reflect current releases and may differ slightly between versions.

<!-- m:70260ef078 -->

