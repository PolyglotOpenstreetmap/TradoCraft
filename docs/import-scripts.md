# Import scripts

Import administrators can preview operator-installed scripts from the Import
screen in Leptos and Flutter. A script declares its required inputs in a JSON
manifest. Leptos uploads selected CSVs. Flutter reads them through its native
file picker on desktop and uploads the bytes. Both use the existing import
file endpoint. File IDs are resolved against the authenticated company.

## Edit Dart source in Leptos

Open **Administration → Scripts → Dart editor**. Paste source or
open a local `.dart` file, then use **Save browser draft** to keep a draft
for this backend, company and user in the current browser. Use **Download
.dart** to export the edited source for review and server installation.
Installed scripts use their own manifests and executables.

## Install a script

Set `TRADOCRAFT_SCRIPT_DIR` to a server directory writable only by deployment
operators. Add one JSON manifest per script and install its executable outside
the application repository. For Dart, build a reviewed script with
`dart compile exe path/to/script.dart -o /absolute/path/to/executable` for the
server's platform.

```json
{
  "id": "normalize-catalog",
  "label": "Normalize catalog",
  "executable": "/opt/tradocraft/scripts/normalize-catalog",
  "inputs": [
    {"key": "catalog", "label": "Catalog CSV", "kind": "file"},
    {"key": "effective", "label": "Effective date", "kind": "date"}
  ],
  "outputs": ["catalog.csv", "issues.txt"]
}
```

The executable receives one argument per input in manifest order, followed by
an output directory name. A file argument is the server-generated relative
path to a CSV copy in an isolated working directory. Dates are ISO calendar
dates. Write the declared UTF-8 files to the output directory. Exit with 0
for a ready preview, 2 for a preview with review issues, or another code for
failure. The API returns the declared text files to the requesting client.
Review and download the files, then use the existing import workflow to apply
them under its normal entity permissions.

Only install trusted executables. The runner clears the child environment,
passes no credentials explicitly, sets a 20-second process timeout and
limits input and returned output to 8 MiB each. Two previews may run at a
time per API process. The working directory and timeout are operational
controls. Installed code runs under the API process's OS identity and must
be treated as trusted server code.
