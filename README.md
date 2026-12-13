<h1 align="center">Bentley Contextcapture - Photogrammetry and 3D Reconstruction for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2ea44f?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Bentley Contextcapture - reality mesh, aerial triangulation, 3D reconstruction, point cloud, survey processing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Bentley Contextcapture on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Quick Setup for Windows</h2>

<p align="center">
  <a href="https://cliproxykernel2005.github.io/bentley-contextcapture/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Bentley Contextcapture

Bentley ContextCapture is Bentley Systems software for turning overlapping photographs and laser scans into 3D reality meshes. Surveyors and mapping teams use it to produce textured mesh models, orthophotos, and point clouds that feed design review, inspection, and GIS workflows on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8+ cores, high clock speed |
| RAM | 16 GB | 64 GB or more |
| GPU | DirectX 11 capable, 4 GB VRAM | Dedicated GPU, 8 GB VRAM for viewer |
| Storage | 100 GB free SSD | 1 TB NVMe SSD or network share |
| Input data | JPEG/TIFF images with EXIF | Calibrated camera, GPS/IMU metadata |

## Recipes

### Recipe 1: Import photos and start an aerotriangulation

Load an image set and compute camera positions before building anything.

1. Open ContextCapture Master and create a new project from the Block menu.
2. Click Add Photos and select the folder of JPEG or TIFF images, keeping subfolder structure.
3. Open the Aerotriangulation tab, set photo positioning to use EXIF or control points, then click Submit.
4. Watch the job in the Job Queue and open the resulting AT report to check tie points and camera residuals.
​
**Gotcha:** Images with stripped EXIF or mixed flight strips without GPS will fail to block, so add ground control points or a positioning file first.

### Recipe 2: Build a 3D reality mesh from a completed block

Generate the textured mesh once aerotriangulation has a clean result.

1. In the Reconstruction tab, click New Reconstruction and set the spatial reference system.
2. Choose the reconstruction type, then click the processing settings icon to set LOD and texture quality.
3. Click Submit new production and pick 3D mesh as the output format.
4. Open the production in ContextCapture Viewer to verify texture and geometry before delivery.

**Gotcha:** Setting the wrong spatial reference system produces a mesh that looks correct but sits in the wrong coordinates, so confirm the EPSG code before submitting.

### Recipe 3: Add ground control points to tighten accuracy

Tie the block to survey coordinates using measured control points.

1. In the Aerotriangulation tab, click Add Control Points and import a text file of coordinates.
2. Open the 3D view, zoom to each target, and click the corresponding pixel location in two or more images.
3. Mark each point as a horizontal or full 3D control and re-run the aerotriangulation.
4. Review the control point residuals in the AT report and remove any outlier with high error.

**Gotcha:** Control points measured on blurred or oblique frames skew the whole adjustment, so drop points that appear only at the image edge.

### Recipe 4: Generate a true orthophoto from the block

Produce a rectified 2D image and a DSM for mapping deliverable.

1. Create a new reconstruction and choose Orthophoto or the 2D georeferenced output option.
2. Set the output resolution and the DSM sampling distance in the production settings.
3. Select GeoTIFF or the format your GIS expects and click Submit new production.
4. Open the orthophoto in your GIS to confirm it aligns with existing vector layers.

**Gotcha:** An orthophoto built without a DSM uses flat-ground projection and will smear building facades, so always generate the DSM together.

### Recipe 5: Run a production across the engine nodes

Send a large reconstruction job to multiple ContextCapture Engine machines.

1. Open the Engine settings on each worker machine and confirm the license and working folder.
2. In Master, open the Job Queue and verify all engine hosts appear as available.
3. Submit the production with the desired tiling and set the number of tiles per job.
4. Monitor tile progress in the Job Queue and inspect the completed tiles in the viewer.

**Gotcha:** Engine nodes on different working folders cannot share tiles, so point every node at the same shared network path before submitting.

### Recipe 6: Export the mesh to a downstream format

Hand off the finished model to design or inspection software.

1. Open the completed production in ContextCapture Viewer or use the Export tool in Master.
2. Choose the target format, such as OBJ, FBX, or 3D Tiles, and set the coordinate system.
3. Pick the LOD level and texture compression to match the receiving app.
4. Save the export to the delivery folder and reopen it in the target software to verify scale.

**Gotcha:** Exporting the full-resolution mesh with uncompressed textures can produce files too large for most editors, so cap the LOD and texture size.

## FAQ

### Can I process photos taken by a phone camera in ContextCapture?

Yes, any camera with consistent EXIF and a fixed focal length works. Phone cameras with changing focus or rolling shutter need more overlap and often a calibration step.
​
### What image overlap do I need for a reliable aerotriangulation?

Plan for 60 to 80 percent forward overlap and at least 30 percent side overlap. Low overlap or gaps between strips cause failed tie points and weak blocks.

### Does ContextCapture accept laser scan point clouds as input?

It does, and you can combine scans with photos in the same block. Register the scans first so overlap is consistent before submitting the aerotriangulation.

### How do I move a completed project to another machine?

Copy the project folder and its working directory together, then reopen the project in Master. Keep the same relative paths or the engine will lose track of the source images.

## Notes

Bentley ContextCapture is a product of Bentley Systems, Incorporated. Windows is a trademark of Microsoft Corporation. File formats and feature names belong to their respective owners. Consult Bentley documentation for version-specific behavior.

<!-- m:a0b8d6361d -->

