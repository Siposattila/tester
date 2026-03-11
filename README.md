# Tester

A tool that was purely written for one job. Run tests...

## Usage

```
tester dotnet /path/to/input/ /path/to/output/
```

## Options

```
The cli interface flags that are needed for the tester to run

Usage: tester <TARGET> <INPUT_PATH> <OUTPUT_PATH>

Arguments:
  <TARGET>       The target the tester will try to run the tests with
  <INPUT_PATH>   The input path of the of the projects that are needed to be tested
  <OUTPUT_PATH>  The output path where the results should be produced

Options:
  -h, --help  Print help
```

## Available Targets

- dotnet

Feel free to implement more targets if you need a tool like this. :3
