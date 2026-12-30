# Raincheck 3D

The importer fixture contains a tetrahedron with one material and the embedded Raincheck logo.

# Spinning cat

`spinning-cat.glb` is "Oiiaioooooiai Cat" by Zhuier
(https://sketchfab.com/3d-models/oiiaioooooiai-cat-30d27bf7fb224849b76e208a6eccdb36),
under CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/): 15,774
triangles, one morph target (the cat flattened into a loaf) and its spin
animation.

Changes from the author's file: the 4096 x 4096 PNG colour texture is
reduced to 1024 x 1024 and stored as a JPEG, and the `.gltf`, its `.bin`
and the texture are packed into one GLB. The geometry, the morph target and
the animation are untouched. The author, the source and the licence stay in
the file's `asset.extras`, with a note of these changes.

The viewer reads the mesh, its morph target and its texture
(`crates/raincheck-viewer/src/scene/spinning_cat.rs`); it moves the cat itself.
