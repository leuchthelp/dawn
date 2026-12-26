import 'dart:math';

import 'package:dawn_ui/src/providers/providers.provider.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:dawn_ui/src/rust/frb_generated.dart';
import 'package:flutter_scene/scene.dart';
import 'package:vector_math/vector_math.dart' as vm;

Future<void> main() async {
  await RustLib.init();
  runApp(ProviderScope(child: const Dawn()));
}

class Dawn extends HookConsumerWidget {
  const Dawn({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return MaterialApp(home: Scaffold(body: FirstScene()));
  }
}

class FirstScene extends HookConsumerWidget {
  const FirstScene({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final bytes = ref.watch(textureProvider);

    switch (bytes) {
      case AsyncValue(:final value?):
        var src = Texture2D.fromData(
          value,
          1440,
          721,
          format: DataTextureFormat.rgba8,
        );

        return SceneView.declarative(
          loadingBuilder: (context, progress) =>
              const Center(child: CircularProgressIndicator()),
          exposure: 1.4,
          cameraBuilder: (elapsed) {
            final t = elapsed.inMicroseconds / 1e7;
            return PerspectiveCamera(
              position: vm.Vector3(sin(t) * 5, 2, cos(t) * 5),
              target: vm.Vector3(0, 0, 0),
            );
          },
          children: [
            SceneMesh(
              geometry: SphereGeometry(radius: 1.4),
              material: PhysicallyBasedMaterial()..baseColorTexture = src,
            ),
          ],
        );
      case AsyncValue(hasError: true):
        return Text('Error: ${bytes.error}');
      // If we're neither in data state nor in error state, then we're in loading state.
      case AsyncValue():
        return const CircularProgressIndicator();
    }
  }
}
