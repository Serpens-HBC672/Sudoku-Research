package io.github.serpenshbc672.sudoku

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import io.github.serpenshbc672.engine.Finding
import io.github.serpenshbc672.engine.Proof
import io.github.serpenshbc672.engine.ProofGroup

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun ProofDetails(hint: Finding, proof: Proof, layer: Int?, cycleLayer: () -> Unit) {
    val r = LocalContext.current.resources
    var expanded by remember(hint) { mutableStateOf(false) }
    if (proof.groups.isNotEmpty()) {
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            val markers =
                proof.groups.indices.distinctBy {
                    proof.groups[it].role to proofTone(proof.groups, it)
                }
            for (index in markers.take(6)) ProofGroupLabel(proof.groups, index)
        }
    }
    if (proof.paths.isNotEmpty()) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(
                stringResource(R.string.proof_strong_legend),
                color = colors.proofAccent(ProofTone.Blue),
            )
            Text(
                stringResource(R.string.proof_weak_legend),
                color = colors.proofAccent(ProofTone.Violet),
            )
        }
    }
    val count = maxOf(proof.paths.size, proof.branches.size)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        if (count > 1)
            TextButton(cycleLayer) {
                Text(
                    if (layer == null) stringResource(R.string.proof_all_layers, count)
                    else stringResource(R.string.proof_selected_layer, layer + 1, count)
                )
            }
        TextButton({ expanded = true }) { Text(stringResource(R.string.proof_details)) }
    }
    if (expanded) {
        AlertDialog(
            onDismissRequest = { expanded = false },
            title = { Text(techniqueName(hint.technique, hint.kind)) },
            text = {
                Column(
                    Modifier.verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    for ((index, group) in proof.groups.withIndex()) {
                        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            ProofGroupLabel(proof.groups, index)
                            if (group.houses.isNotEmpty())
                                Text(
                                    group.houses.joinToString(stringResource(R.string.separator)) {
                                        r.unitName(it)
                                    }
                                )
                            if (group.candidates.isNotEmpty())
                                Text(r.factLines(group.candidates).joinToString("\n"))
                            else if (group.cells.isNotEmpty())
                                Text(
                                    group.cells.joinToString(stringResource(R.string.separator)) {
                                        r.coordinate(it)
                                    }
                                )
                        }
                    }
                    for ((index, path) in proof.paths.withIndex()) {
                        if (layer != null && layer != index) continue
                        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            Text(
                                stringResource(R.string.proof_path_number, index + 1),
                                fontWeight = FontWeight.SemiBold,
                            )
                            for ((edge, kind) in path.nodes.zipWithNext().zip(path.links)) {
                                Text(r.linkDescription(edge.first, kind, edge.second))
                            }
                        }
                    }
                    for (branch in proof.branches.focusing(layer)) {
                        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
                            Text(r.branchAssumption(branch), fontWeight = FontWeight.SemiBold)
                            Text(r.branchDescription(branch))
                        }
                    }
                }
            },
            confirmButton = {
                TextButton({ expanded = false }) { Text(stringResource(R.string.close)) }
            },
        )
    }
}

@Composable
private fun ProofGroupLabel(groups: List<ProofGroup>, index: Int) {
    val group = groups[index]
    val label = stringResource(proofRoleLabel(group.role))
    val indexWithinRole = (0 until index).count { groups[it].role == group.role }
    val showNumber = groups.count { it.role == group.role } > 1
    Row(verticalAlignment = Alignment.CenterVertically) {
        Box(
            Modifier.size(9.dp)
                .background(colors.proofAccent(proofTone(groups, index)), CircleShape)
        )
        Spacer(Modifier.width(6.dp))
        Text(
            if (showNumber) stringResource(R.string.proof_group_number, label, indexWithinRole + 1)
            else label,
            style = MaterialTheme.typography.bodySmall,
            fontWeight = FontWeight.SemiBold,
        )
    }
}
