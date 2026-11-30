// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'providers.provider.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning

@ProviderFor(texture)
final textureProvider = TextureProvider._();

final class TextureProvider
    extends
        $FunctionalProvider<
          AsyncValue<Uint8List>,
          Uint8List,
          FutureOr<Uint8List>
        >
    with $FutureModifier<Uint8List>, $FutureProvider<Uint8List> {
  TextureProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'textureProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$textureHash();

  @$internal
  @override
  $FutureProviderElement<Uint8List> $createElement($ProviderPointer pointer) =>
      $FutureProviderElement(pointer);

  @override
  FutureOr<Uint8List> create(Ref ref) {
    return texture(ref);
  }
}

String _$textureHash() => r'ada581e8b0d1849a6ea274f0c942cf111fd9f927';
