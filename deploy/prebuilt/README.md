# Prebuilt Artifacts

This directory stores release artifacts consumed by:

- `Dockerfile.prebuilt`
- `Dockerfile.prebuilt.cn`

Generate artifacts from the repository root:

```bash
scripts/build-prebuilt.sh
```

The generated binary, configs, prompts, and `BUILD_INFO` file are ignored by git.
