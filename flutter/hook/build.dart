import 'package:flutter_rust_bridge_hooks/flutter_rust_bridge_hooks.dart';
import 'package:flutter_scene/build_hooks.dart';

void main(List<String> args) async {
  await build(args, (input, output) async {
    // Import .glb and .fscene sources under assets/, loadable by source path
    // with loadScene (and hot-reloadable). A no-op when there are no scenes.
    buildScenes(buildInput: input, buildOutput: output);
    // Compile .fmat materials under assets/, loadable by source path with
    // loadFmatMaterial (and hot-reloadable). A no-op when there are none.
    var buildMatPromise = buildMaterials(
      buildInput: input,
      buildOutput: output,
    );

    var frbBuilderPromise = FlutterRustBridgeNativeAssetsBuilder(
      cratePath: '../dawn-api',
    ).run(input: input, output: output);

    await (buildMatPromise, frbBuilderPromise).wait;
  });
}
