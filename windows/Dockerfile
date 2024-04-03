# escape=`

# Use servercore as the base for the build stage
FROM mcr.microsoft.com/windows/servercore:ltsc2019

# Install prerequisites (VC Redist, Chocolatey, Git, etc.)
ADD https://download.microsoft.com/download/6/A/A/6AA4EDFF-645B-48C5-81CC-ED5963AEAD48/vc_redist.x64.exe /vc_redist.x64.exe
RUN start /wait C:\vc_redist.x64.exe /quiet /norestart

# Install Chocolatey
RUN @powershell Set-ExecutionPolicy Bypass -Scope Process -Force; [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12; $env:chocolateyUseWindowsCompression = 'true'; [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; iex ((New-Object System.Net.WebClient).DownloadString('https://chocolatey.org/install.ps1'))

# Install build tools with Chocolatey
RUN choco install git --version 2.23.0 -y && `
choco install ninja --version 1.9.0.20190208 -y && `
choco install activeperl --version 5.24.3.2404 -y && `
choco install nasm --version 2.14.02 -y && `
choco install golang --version 1.13.1 -y && `
choco install cmake --version 3.15.4 --installargs 'ADD_CMAKE_TO_PATH=""System""' -y

# Install Rust
RUN choco install rust -y

# Set the working directory
WORKDIR /usr/src/resource-surveillance

# Copy your source code
COPY . .

# Build your app
RUN cd ./src/surveilr_ux_cli
RUN cargo build --release

# # Use servercore again for the runtime stage
# FROM mcr.microsoft.com/windows/servercore:ltsc2019

# # Copy the built executable from the builder stage
# COPY --from=builder /usr/src/resource-surveillance/target/release/surveilr.exe $HOME/resource-surveillance/releases/resource-surveillance-windows.exe

# Set the path to the directory containing the executable
# WORKDIR /usr/local/bin

# # Command to run the executable
# CMD ["myapp.exe"]
