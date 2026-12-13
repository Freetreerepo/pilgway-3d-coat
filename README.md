<h1 align="center">Pilgway 3D Coat - Sculpting and Texture Painting for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6f42c1?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Pilgway 3D Coat - voxel sculpting, texture painting, retopology, PBR bake</i></p>

<p align="center"><img src="./assets/cover.png" alt="Pilgway 3D Coat on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Install in One Click</h2>

<p align="center">
  <a href="https://freetreerepo.github.io/pilgway-3d-coat/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Pilgway 3D Coat

Pilgway 3D Coat is a 3D sculpting and texture painting application by Pilgway. It combines voxel and surface sculpting, retopology, UV work, and hand-painted or PBR texturing in one toolset, with baking of detail from high-polygon sculpts down to game-ready meshes.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core Intel or AMD, 2.5 GHz | 8 cores or more, 3.5 GHz |
| RAM | 8 GB | 32 GB |
| GPU | OpenGL 4.0 capable, 2 GB VRAM | Discrete GPU, 8 GB VRAM |
| Storage | 10 GB free space | SSD with 50 GB free |
| Workspace | Pen tablet, 1024 pressure levels | Pen display with tilt support |

## Recipes

### Recipe 1: Sculpt a voxel base mesh from a primitive

Block out a volume before committing to surface detail.

1. Create a new scene and pick a Cube or Sphere from the startup primitives.
2. Switch to the Voxel room and use Build or Clay to add volume.
3. Raise the voxel resolution with the Res+ button as forms get smaller.
4. Use Smooth and Flatten to refine silhouette before moving on.

**Gotcha:** Voxel resolution is fixed per volume, so set it high enough before fine detail or you will blur it later.

### Recipe 2: Paint color and roughness directly on a sculpt

Lay down albedo and surface response on a high-polygon model without UVs.

1. Open the Paint room and choose the Paint With Rect or Paint With Lines tool.
2. Assign a material to the brush and set the Color and Roughness channels.
3. Use a stencil or alpha for surface variation, then feather edges with Softness.
4. Check the result under MatCap and studio lighting before exporting.

**Gotcha:** Painting in Paint room on a voxel object requires the surface to be baked or a paint object created first.

### Recipe 3: Retopologize a sculpt into a game-ready mesh

Build clean quad topology over a dense sculpt for animation.

1. Enter the Retopo room and add a new Retopo Group.
2. Use Points/Faces or Strokes to draw quads across one side of the model.
3. Enable Symmetry on the X axis to mirror the topology.
4. Run Relax and then Snap to surface to conform the cage.

**Gotcha:** Retopo geometry only follows the reference if the sculpt remains the visible reference object in the scene.

### Recipe 4: Bake normal and ambient occlusion maps

Transfer high-poly detail onto the retopo mesh as texture maps.

1. Open the Bake Scan Settings dialog from the Retopo room.
2. Set the high-poly source and the low-poly retopo mesh as bake targets.
3. Choose Normal, Ambient Occlusion, and Curvature as output maps.
4. Set resolution, then run Bake and preview each map in the Paint room.

**Gotcha:** A cage offset that is too small clips detail; widen the scan distance if you see missing edges in the bake.
​
### Recipe 5: Unwrap UVs for a texture-ready asset

Generate usable UV islands before exporting to a game engine.

1. Switch to the UV room and open the Unwrap dialog.
2. Mark seams with the Mark Seams tool along hidden edges.
3. Run Unwrap and pick the packing method and island padding.
4. Preview the layout in the 2D texture view and adjust scale if needed.

**Gotcha:** Overlapping islands will break baking and painting, so verify the packing step actually separated them.

### Recipe 6: Export the finished asset for a game engine

Send mesh and textures out in a format the target engine accepts.

1. Use File > Export from the Paint or Retopo room.
2. Choose FBX or OBJ for the mesh and select the texture map set.
3. Set texture resolution and file format (PNG or TGA) for the maps.
4. Import into your engine and confirm material channels map correctly.

**Gotcha:** Exporting from the wrong room can omit retopo geometry or textures; check the export preset before writing files.

## FAQ

### Can I work with multiple objects in one 3D Coat scene?

Yes. Use the Scene palette to add, hide, and switch between objects, and each voxel volume keeps its own resolution setting.

### Does 3D Coat support PBR material channels?
​
Yes. The Paint room handles albedo, roughness, metalness, normal, and emissive channels, which can be previewed and exported as separate maps.

### What file formats can I import for sculpting?

OBJ, PLY, STL, FBX, and several point cloud formats import into the Sculpt or Paint rooms, with export back to the common mesh formats.

### How does 3D Coat handle very dense sculpts on limited memory?

Voxel volumes can be split into separate objects and surface mode used for lighter meshes, which keeps per-object memory lower than one large volume.

## Notes

Pilgway 3D Coat is a commercial product of Pilgway. Windows, OpenGL, and FBX are referenced for compatibility only. Feature names and menu paths follow the shipping application and may change between releases.

<!-- m:17dee3bb01 -->

