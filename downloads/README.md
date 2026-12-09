# downloads

Large archives here are **Git LFS** objects. Root `.gitattributes` sends
`*.tar.gz`, `*.zip`, and `*.apk` through `filter=lfs`. A clone without Git LFS
only gets a small pointer file, not the archive.

Install the tool and fetch the bytes:

```powershell
pwsh -File scripts/install-git-lfs.ps1
```

```bash
sh scripts/install-git-lfs.sh
```

The OpenJDK 17 Temurin Linux x64 archive is already in Git LFS:

| File | Bytes | SHA-256 |
|------|------:|---------|
| `OpenJDK17U-jdk_x64_linux_hotspot_17.0.11_9.tar.gz` | 192396023 | `aa7fb6bb342319d227a838af5c363bfa1b4a670c209372f9e6585bd79da6220c` |

Do not commit a second copy as a normal Git blob. `git add` of a matching
`*.tar.gz` stores a pointer. Push the LFS object with the branch (`git push`
uploads it when the Git LFS hooks are installed).

## .NET SDK archive

```bash
mkdir -p $HOME/dotnet && tar zxf dotnet-sdk-9.0.200-linux-x64.tar.gz -C $HOME/dotnet
export DOTNET_ROOT=$HOME/dotnet
export PATH=$PATH:$HOME/dotnet
```
