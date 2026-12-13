<h1 align="center">Mastercam - CAD/CAM Toolpath Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-4c9a2a?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Mastercam - CNC programming, dynamic milling, toolpath verification</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mastercam on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup and Launch</h2>

<p align="center">
  <a href="https://billysheikh.github.io/mastercam/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Mastercam

Mastercam is a CAD/CAM application from CNC Software that combines part modeling, toolpath generation, and program verification in one Windows environment. Machinists and programmers use it to move from a 3D model to machine-ready G-code with control over stock removal and tool engagement.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5, 2.4 GHz | Intel Core i7 or Xeon, 3.0 GHz+ |
| RAM | 8 GB | 32 GB or more |
| GPU | DirectX 11 card, 2 GB VRAM | Workstation card, 8 GB VRAM |
| Storage | 20 GB free SSD space | 100 GB NVMe SSD |
| Machine link | USB or Ethernet to control | Ethernet with DNC/network support |

## Recipes

### Recipe 1: Set up a stock model for a 2D pocket

Start from a solid and define the raw stock before cutting a pocket.

1. Open the part with File > Open and select the solid model.
2. Choose Machine > Stock setup and pick "Bounding box" or a solid body as the stock source.
3. Set the Z axis and stock offset in the Stock Setup dialog, then confirm.
4. Switch to the Machine tab and pick a mill machine definition matching your control.

**Gotcha:** If the stock is defined after the toolpath, regenerate the operation or the pocket will be cut against the original bounding box.

### Recipe 2: Create a dynamic mill toolpath

Use the dynamic milling strategy to keep tool engagement constant in a slot or pocket.

1. On the Toolpaths tab, choose 2D > Dynamic Mill.
2. Select the pocket boundary or chain, then confirm the cutting direction.
3. In the Dynamic Mill parameters, set stepover as a percentage of tool diameter and enable chip thinning.
4. Set the lead-in and lead-out to helical entry, then preview with Backplot.

**Gotcha:** Dynamic milling depends on accurate stock definition, so a stale stock model will produce air cuts or gouges on the first pass.

### Recipe 3: Verify a program before cutting

Run the toolpath simulation to catch gouges and rapid collisions.

1. In the Toolpaths manager, click Verify and choose the stock model to simulate.
2. Set the machine simulation option to include the holder and fixture.
3. Run the simulation, then use the Compare to model option to color excess or leftover material.
4. Save the verification result if you need an audit record for the job.

**Gotcha:** Machine simulation only checks collisions against the machine definition loaded in the file, so load the correct post and machine before verifying.
​
### Recipe 4: Post a toolpath to G-code

Convert the verified operations into a program for a specific control.
​
1. Select the machine group in the Toolpaths manager.
2. Click G1 (post) and pick the post processor that matches your control, for example a Fanuc or Haas post.
3. In the post dialog, set the output file name and extension (.NC or .TXT as your control expects).
4. Review the generated code in the editor, checking tool numbers and work offsets.
​
**Gotcha:** Post output depends on the machine and control definition in the file, so a mismatch between the post and the control silently produces wrong M-codes.

### Recipe 5: Import a STEP file and prep geometry

Bring in customer geometry and make it machinable.

1. Use File > Open and choose the STEP or IGES file type.
2. In the import dialog, pick the units and healing options for the incoming model.
3. Run Analyze > Check solid to find gaps or open edges.
4. Use Create > Curve on edges to extract wireframe for 2D chaining.

**Gotcha:** Imported STEP solids often carry duplicate faces, which will break contour chaining until the body is healed or simplified.

### Recipe 6: Set up toolpath transforms for multiple parts

Program one operation and repeat it across a fixture array.

1. Create the first toolpath on the master part and verify it.
2. Right-click the operation and choose Toolpath > Transform.
3. Set the transform type to rectangular array and enter the X and Y counts and spacing.
4. Choose whether to copy or mirror the source operation, then regenerate.

**Gotcha:** Transformed operations reuse the source tool and offsets, so any fixture offset change must be applied to the source op before the transform regenerates.

## FAQ

### What file formats can Mastercam open directly?

Mastercam reads native MCAM files plus STEP, IGES, SAT, Parasolid, and DXF, and many installs add SolidWorks and other direct translators depending on the license.

### How do I fix a toolpath that gouges the part?

Run Verify with Compare to model, inspect the stock color map, then check stock definition, stock-to-leave settings, and the lead-in geometry on the affected operation.

### Can I reuse a post processor between machines?

Yes if the controls share a definition, but each machine definition should still be saved separately so M-codes, offsets, and axis limits match the actual control.

### Where are my posts and machine definitions stored?

They live under the shared Mastercam folder, typically C:\Users\Public\Documents\Shared Mastercam, with posts in the Posts subfolder and machine definitions in the Machine folder.

## Notes

Mastercam is a registered trademark of CNC Software, LLC. This page describes workflows for the Windows desktop release only, and menu names may differ slightly by version. Refer to CNC Software for licensing and current release details.

<!-- m:3f49f1fcc3 -->
