FROM wazuh/wazuh-manager:4.14.11@sha256:5294323d7623bc9e20a80f89332a9c8553e21e99fb31a69a91377fa2dec013d2
COPY ossec.conf /wazuh-config-mount/etc/ossec.conf
COPY rules/gapura_rules.xml /wazuh-config-mount/etc/rules/gapura_rules.xml
COPY integrations/ /var/ossec/integrations/
RUN sed -i 's/\r$//' /var/ossec/integrations/custom-gapura /var/ossec/integrations/custom-gapura.py \
 && chown root:wazuh /var/ossec/integrations/custom-gapura /var/ossec/integrations/custom-gapura.py \
 && chmod 750 /var/ossec/integrations/custom-gapura /var/ossec/integrations/custom-gapura.py
