{ openvpn, fetchpatch }:

openvpn.overrideAttrs (oldAttrs: rec {
  patches = [
    (fetchpatch {
      url =
        "https://raw.githubusercontent.com/samm-git/aws-vpn-client/master/openvpn-v2.6.12-aws.patch";
      hash = "sha256-CxiWV7z7xvPrW8qcXd2YEZcvn1/+aA7ZuN8HLCcO8n0=";
    })
  ];
})
